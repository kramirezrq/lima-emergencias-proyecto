//! Mensajes de radio: del texto de la unidad a un ReporteDeCampo validado.
use crate::espera::{esperar, ESPERA_MAX};
use crate::lugar;
use lima_contratos::puertos::{InterpreteDeRadio, TranscriptorDeVoz};
use lima_contratos::{CategoriaRadio, ErrorDeContrato, Evento, MapaDeLima, ReporteBorrador, UnidadId};

/// El modelo, visto por el agente: recibe el texto y devuelve un borrador o un error.
pub type Interprete = Box<dyn Fn(&str) -> Result<ReporteBorrador, ErrorDeContrato> + Send>;

/// Error que se usa cuando el modelo no contesta o tarda mas que el tope.
fn sin_respuesta() -> ErrorDeContrato {
    ErrorDeContrato::Servicio("el servicio no respondio a tiempo".into())
}

/// Envuelve cualquier implementacion del puerto (la grabada o la real).
pub fn adaptar<I: InterpreteDeRadio + Send + 'static>(interprete: I) -> Interprete {
    Box::new(move |texto| esperar(interprete.interpretar(texto), ESPERA_MAX).unwrap_or_else(|| Err(sin_respuesta())))
}

/// Agente sin modelo conectado: todo mensaje termina como reporte Otro con el texto original.
pub fn ausente() -> Interprete {
    Box::new(|_| Err(ErrorDeContrato::Servicio("sin interprete de radio conectado".into())))
}

/// Pasa un audio de radio a texto con el puerto de voz.
pub fn transcribir<T: TranscriptorDeVoz>(transcriptor: &T, audio: &[u8]) -> Result<String, ErrorDeContrato> {
    esperar(transcriptor.transcribir(audio), ESPERA_MAX).unwrap_or_else(|| Err(sin_respuesta()))
}

/// El borrador del modelo solo se usa si esta completo y su confianza esta entre 0 y 1.
fn valido(borrador: &ReporteBorrador) -> bool {
    borrador.confianza.is_finite()
        && (0.0..=1.0).contains(&borrador.confianza)
        && !borrador.detalle.trim().is_empty()
}

/// Reporte que se publica cuando no hay interpretacion: el mensaje nunca se pierde.
pub fn sin_interpretar(unidad: &UnidadId, texto: &str) -> Evento {
    Evento::ReporteDeCampo {
        unidad: unidad.clone(),
        categoria: CategoriaRadio::Otro,
        nodo: None,
        detalle: texto.to_string(),
        confianza: 0.0,
    }
}

/// Convierte la respuesta del modelo en eventos. El texto de la unidad es un dato: de aqui solo
/// pueden salir un ReporteDeCampo y, si corresponde, un UnidadAveriada. Nunca una orden.
pub fn reportar(
    unidad: &UnidadId,
    texto: &str,
    respuesta: Result<ReporteBorrador, ErrorDeContrato>,
    mapa: &MapaDeLima,
    confianza_min: f32,
) -> Vec<Evento> {
    let borrador = match respuesta {
        Ok(borrador) => borrador,
        // El modelo fallo o no respondio.
        Err(_) => return vec![sin_interpretar(unidad, texto)],
    };
    // Una salida que no valida se descarta entera: no se publica nada a medias.
    if !valido(&borrador) {
        return Vec::new();
    }
    let dudoso = borrador.confianza < confianza_min;
    let detalle = if dudoso { format!("DUDOSO: {}", borrador.detalle) } else { borrador.detalle.clone() };
    let mut eventos = vec![Evento::ReporteDeCampo {
        unidad: unidad.clone(),
        categoria: borrador.categoria,
        nodo: borrador.lugar.as_deref().and_then(|l| lugar::resolver(mapa, l)),
        detalle,
        confianza: borrador.confianza,
    }];
    // Un reporte dudoso nunca declara averiada a la unidad.
    if borrador.categoria == CategoriaRadio::Averia && !dudoso {
        eventos.push(Evento::UnidadAveriada { unidad: unidad.clone(), causa: borrador.detalle });
    }
    eventos
}

/// Tasa de error por palabra (WER): cambios minimos para pasar de lo oido a lo dicho,
/// dividido por las palabras dichas. 0 es perfecto.
pub fn wer(referencia: &str, hipotesis: &str) -> f64 {
    let dicho: Vec<String> = referencia.split_whitespace().map(str::to_lowercase).collect();
    let oido: Vec<String> = hipotesis.split_whitespace().map(str::to_lowercase).collect();
    if dicho.is_empty() {
        return if oido.is_empty() { 0.0 } else { 1.0 };
    }
    let mut fila: Vec<usize> = (0..=oido.len()).collect();
    for (i, palabra) in dicho.iter().enumerate() {
        let mut diagonal = fila[0];
        fila[0] = i + 1;
        for (j, otra) in oido.iter().enumerate() {
            let costo = if palabra == otra { diagonal } else { diagonal + 1 };
            diagonal = fila[j + 1];
            fila[j + 1] = costo.min(fila[j] + 1).min(diagonal + 1);
        }
    }
    fila[oido.len()] as f64 / dicho.len() as f64
}
