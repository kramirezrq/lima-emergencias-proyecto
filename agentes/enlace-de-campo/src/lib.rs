//! E10 · Enlace de campo. Ver docs/agentes/E10-enlace-de-campo.md
// Modulos internos: cada uno tiene una sola responsabilidad.
mod espera;
mod gps;
mod lugar;
mod radio;
mod voz;

use gps::{MemoriaGps, VigiaGps};
use lima_contratos::puertos::{InterpreteDeRadio, TranscriptorDeVoz};
use lima_contratos::{Agente, AgenteId, Contexto, ErrorDeContrato, Evento, Mensaje, UnidadId};
use radio::{MemoriaRadio, Radio};
use serde::{Deserialize, Serialize};
use voz::Interprete;

pub use radio::SEMILLA_RADIO;
pub use voz::wer;

/// El canal de las unidades: vigila su GPS, les transmite las ordenes por radio
/// e interpreta lo que dicen.
pub struct EnlaceDeCampo {
    /// Fichas de las unidades y vigilancia del silencio de GPS.
    gps: VigiaGps,
    /// Ordenes en curso, en espera de plan y ya confirmadas.
    radio: Radio,
    /// El modelo que clasifica los mensajes de radio.
    interprete: Interprete,
}

/// Lo que el agente recuerda: ultimo ping de cada unidad y ordenes pendientes o confirmadas.
#[derive(Serialize, Deserialize)]
struct Memoria {
    /// Fichas de las unidades tal como se guardan.
    gps: MemoriaGps,
    /// Ordenes tal como se guardan.
    radio: MemoriaRadio,
}

impl Default for EnlaceDeCampo {
    /// Sin modelo conectado: los mensajes de radio salen como reporte Otro con el texto original.
    fn default() -> Self {
        Self { gps: VigiaGps::default(), radio: Radio::default(), interprete: voz::ausente() }
    }
}

// Construccion, memoria y entrada de audio.
impl EnlaceDeCampo {
    /// Conecta el modelo que interpreta los mensajes de radio (el grabado o el real).
    pub fn con_interprete<I: InterpreteDeRadio + Send + 'static>(interprete: I) -> Self {
        Self { interprete: voz::adaptar(interprete), ..Self::default() }
    }

    /// Guarda la memoria del agente como texto, para sobrevivir a una caida.
    pub fn guardar(&self) -> Result<String, ErrorDeContrato> {
        let memoria = Memoria { gps: self.gps.guardar(), radio: self.radio.guardar() };
        Ok(serde_json::to_string(&memoria)?)
    }

    /// Recupera la memoria guardada: el agente sigue donde quedo, sin repetir lo ya confirmado.
    pub fn restaurar(mut self, memoria: &str) -> Result<Self, ErrorDeContrato> {
        let memoria: Memoria = serde_json::from_str(memoria)?;
        self.gps = VigiaGps::restaurar(memoria.gps);
        self.radio = Radio::restaurar(memoria.radio);
        Ok(self)
    }

    /// Entrada que no es un evento: un audio de radio. Se pasa a texto y se trata como MensajeRadio.
    pub fn recibir_audio<T: TranscriptorDeVoz>(
        &mut self,
        unidad: &UnidadId,
        audio: &[u8],
        transcriptor: &T,
        ctx: &Contexto,
    ) -> Vec<Evento> {
        match voz::transcribir(transcriptor, audio) {
            Ok(texto) => self.mensaje_de_radio(unidad, &texto, ctx),
            Err(_) => vec![voz::sin_interpretar(unidad, "audio de radio sin transcribir")],
        }
    }

    /// Interpreta un mensaje de radio y publica su reporte; si es una averia, deja de vigilar la unidad.
    fn mensaje_de_radio(&mut self, unidad: &UnidadId, texto: &str, ctx: &Contexto) -> Vec<Evento> {
        let respuesta = (self.interprete)(texto);
        let eventos = voz::reportar(unidad, texto, respuesta, ctx.mapa, ctx.doctrina.enlace.confianza_min);
        if eventos.iter().any(|e| matches!(e, Evento::UnidadAveriada { .. })) {
            self.gps.averia(unidad, ctx.ahora_s);
        }
        eventos
    }
}

// El contrato comun de todos los agentes: identidad, que escucha, y que hace con cada evento y cada tick.
impl Agente for EnlaceDeCampo {
    /// Nombre con el que el agente firma lo que publica.
    fn id(&self) -> AgenteId { AgenteId::nuevo("enlace-de-campo") }

    /// Los cinco eventos que le interesan: posicion, asignacion, averia, plan aprobado y mensaje de radio.
    fn escucha(&self, evento: &Evento) -> bool {
        matches!(
            evento,
            Evento::UnidadEn { .. } | Evento::UnidadAsignada { .. } | Evento::UnidadAveriada { .. }
                | Evento::PlanAprobado { .. } | Evento::MensajeRadio { .. }
        )
    }

    /// Reparte cada evento a la pieza que lo atiende (GPS, radio o voz) y devuelve lo que haya que publicar.
    fn manejar(&mut self, entrada: &Mensaje, ctx: &Contexto) -> Vec<Evento> {
        let enlace = &ctx.doctrina.enlace;
        match &entrada.evento {
            Evento::UnidadEn { unidad, nodo, .. } => {
                return self.gps.ping(unidad, *nodo, entrada.t).into_iter().collect();
            }
            Evento::UnidadAveriada { unidad, .. } => self.gps.averia(unidad, entrada.t),
            Evento::UnidadAsignada { unidad, incidente, plan_id, .. } => {
                let clave = (unidad.clone(), incidente.clone());
                self.radio.asignar(clave, *plan_id, entrada.t, enlace);
            }
            Evento::PlanAprobado { plan_id } => self.radio.aprobar(*plan_id, entrada.t, enlace),
            Evento::MensajeRadio { unidad, texto } => return self.mensaje_de_radio(unidad, texto, ctx),
            _ => {}
        }
        Vec::new()
    }

    /// En cada paso del reloj revisa silencios de GPS y ordenes vencidas. Usa solo el tiempo de la simulacion.
    fn al_tick(&mut self, ctx: &Contexto) -> Vec<Evento> {
        let enlace = &ctx.doctrina.enlace;
        let mut eventos = self.gps.revisar(ctx.ahora_s, enlace.silencio_max_s);
        eventos.extend(self.radio.revisar(ctx.ahora_s, enlace));
        eventos
    }
}

// Prueba del propio archivo: el filtro de eventos.
#[cfg(test)]
mod pruebas {
    use super::*;

    /// Arma un evento a partir de su texto JSON.
    fn evento(json: &str) -> Evento {
        serde_json::from_str(json).expect("evento de ejemplo válido")
    }

    /// Escucha sus cinco eventos y no escucha uno ajeno (IncidenteReportado).
    #[test]
    fn escucha_lo_que_dice_su_documento() {
        let agente = EnlaceDeCampo::default();
        for json in [
            r#"{"ev":"UnidadEn","unidad":"U-1","nodo":1,"restante_m":10.0}"#,
            r#"{"ev":"UnidadAsignada","unidad":"U-1","incidente":"INC-1"}"#,
            r#"{"ev":"UnidadAveriada","unidad":"U-1","causa":"x"}"#,
            r#"{"ev":"PlanAprobado","plan_id":1}"#,
            r#"{"ev":"MensajeRadio","unidad":"U-1","texto":"atascado en Benavides, falla el motor"}"#
        ] {
            assert!(agente.escucha(&evento(json)), "debe escuchar {json}");
        }
        assert!(!agente.escucha(&evento(r#"{"ev":"IncidenteReportado","id":"INC-1","tipo":"robo","nodo":1,"distrito":"Surco","gravedad":3,"nivel_emergencia":1}"#)));
    }
}
