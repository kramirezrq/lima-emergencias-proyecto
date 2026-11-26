//! Entrada HTTP con dirección separada y rechazo explícito. No cambia los puertos contractuales.
use crate::{modelo::ExtractorHttp, validacion, Admision, CatalogoVias, ErrorAdmision, Llamada};
use lima_contratos::{Contexto, Evento, IncidenteBorrador};
use serde_json::{json, Value};

pub const INSTRUCCION_DIRECCION: &str = include_str!("instruccion_direccion.txt");
pub const ESQUEMA_DIRECCION: &str = include_str!("esquema_direccion.json");

pub struct DireccionExtraida {
    pub borrador: IncidenteBorrador,
    pub cuadra: Option<u16>,
    pub distrito: Option<String>,
}

pub enum SalidaExtractor {
    Borrador(DireccionExtraida),
    Abstencion { motivo: String },
}

/// Adaptador conservado: una abstención nunca se convierte en IncidenteBorrador.
pub fn interpretar_direccion(contenido: &str) -> Result<DireccionExtraida, String> {
    match interpretar_salida(contenido)? {
        SalidaExtractor::Borrador(borrador) => Ok(borrador),
        SalidaExtractor::Abstencion { motivo } => Err(format!("no se identifica una emergencia: {motivo}")),
    }
}

/// Conversión declarada del objeto nuevo; no modifica respuestas almacenadas ni el catálogo.
pub fn interpretar_salida(contenido: &str) -> Result<SalidaExtractor, String> {
    let datos: Value = serde_json::from_str(contenido).map_err(|e| format!("JSON inválido: {e}"))?;
    let campos = ["tipo", "via", "cuadra", "distrito", "nodo", "gravedad", "nivel_emergencia", "heridos"];
    let objeto = datos.as_object().ok_or("se esperaba un objeto")?;
    if objeto.len() != campos.len() || !campos.iter().all(|k| objeto.contains_key(*k)) {
        return Err("campos distintos del esquema de dirección".into());
    }
    if !datos["nodo"].is_null() {
        return Err("nodo debe ser null: sólo el catálogo decide el nodo".into());
    }
    let cuadra = if datos["cuadra"].is_null() {
        None
    } else {
        Some(
            datos["cuadra"]
                .as_u64()
                .filter(|n| (1..=9999).contains(n))
                .ok_or("cuadra debe ser entero1..9999 o null")? as u16,
        )
    };
    let distrito = if datos["distrito"].is_null() {
        None
    } else {
        Some(
            datos["distrito"]
                .as_str()
                .filter(|s| !s.trim().is_empty() && s.len() <= 128)
                .ok_or("distrito debe ser texto1..128 o null")?
                .to_owned(),
        )
    };
    let via = datos["via"]
        .as_str()
        .filter(|s| !s.trim().is_empty() && s.len() <= 512)
        .ok_or("via debe ser sólo el nombre, texto1..512")?;
    for (campo, min, max) in [("gravedad", 1, 5), ("nivel_emergencia", 1, 3), ("heridos", 0, 1000)] {
        if !datos[campo].as_u64().is_some_and(|n| (min..=max).contains(&n)) {
            return Err(format!("{campo} fuera de rango{min}..{max}"));
        }
    }
    if datos["tipo"].is_null() {
        return Ok(SalidaExtractor::Abstencion {
            motivo: "no hay emergencia declarada; no despachar".into(),
        });
    }
    let contrato = json!({"tipo":datos["tipo"],"via":via,"nodo":null,
        "gravedad":datos["gravedad"],"nivel_emergencia":datos["nivel_emergencia"],"heridos":datos["heridos"]});
    let borrador = crate::extraccion::extraer_borrador(&contrato.to_string())
        .map_err(|e| format!("IncidenteBorrador inválido: {e}"))?;
    Ok(SalidaExtractor::Borrador(DireccionExtraida { borrador, cuadra, distrito }))
}

#[derive(Debug, thiserror::Error)]
#[error("{causa}; motivos={motivos:?}")]
pub struct RechazoExtraccion {
    pub causa: ErrorAdmision,
    pub motivos: Vec<String>,
}

pub struct ExtractoresHttp<'a> {
    pub principal: &'a ExtractorHttp,
    pub alternativa: &'a ExtractorHttp,
    pub catalogo: &'a CatalogoVias,
}

impl Admision {
    /// Hasta tres peticiones totales; el rechazo va separado del texto original al siguiente intento.
    pub async fn recibir_texto_http_localizado(
        &mut self,
        llamada: &Llamada,
        texto: &str,
        servicios: &ExtractoresHttp<'_>,
        ctx: &Contexto<'_>,
    ) -> Result<(), RechazoExtraccion> {
        self.comprobar_llamada(llamada).map_err(|causa| RechazoExtraccion { causa, motivos: vec![] })?;
        if self.descartar_falsa(llamada) {
            return Ok(());
        }
        if texto.trim().is_empty() || texto.len() > 8192 {
            return self
                .pedir_repetir(ErrorAdmision::Transcripcion)
                .map_err(|causa| RechazoExtraccion { causa, motivos: vec![] });
        }
        let mut motivos: Vec<String> = Vec::new();
        for intento in 0..3 {
            let extractor = if intento == 0 { servicios.principal } else { servicios.alternativa };
            let extraida = match extractor.extraer_salida(texto, motivos.last().map(String::as_str)) {
                Ok(SalidaExtractor::Borrador(direccion)) => direccion,
                Ok(SalidaExtractor::Abstencion { motivo }) => {
                    self.terminadas.insert(llamada.id.clone());
                    self.pendientes.push_back(Evento::LlamadaDescartada {
                        motivo: format!("abstención del extractor: {motivo}"),
                    });
                    return Ok(());
                }
                Err(error) => {
                    motivos.push(error);
                    continue;
                }
            };
            let resultado = (|| {
                let mut d = extraida;
                let distrito = d.distrito.ok_or("distrito ausente o dudoso")?;
                if !distrito.trim().eq_ignore_ascii_case(llamada.distrito.trim()) {
                    return Err("distrito extraído no coincide con el distrito confirmado".into());
                }
                let cuadra = d.cuadra.ok_or("cuadra ausente o dudosa: no completar por inferencia")?;
                let literal = crate::cuadra::inequivoca(texto)
                    .ok_or("cuadra no inequívoca en la transcripción: pedir repetir sin inferir")?;
                if literal != cuadra {
                    return Err(
                        "cuadra extraída no coincide con el número explícito de la transcripción".into()
                    );
                }
                let via_catalogo = format!("{} cuadra {}", d.borrador.via.trim(), cuadra);
                let nodo =
                    servicios.catalogo.resolver(&via_catalogo, &distrito, None, ctx.mapa).map_err(|e| {
                        format!(
                            "catálogo rechazó vía={:?}, cuadra={cuadra}, distrito={distrito:?}: {e}",
                            d.borrador.via
                        )
                    })?;
                d.borrador.via = via_catalogo;
                d.borrador.nodo = Some(nodo);
                validacion::incidente(llamada, d.borrador, ctx)
                    .map_err(|e| format!("validación de IncidenteBorrador/doctrina: {e}"))
            })();
            match resultado {
                Ok(incidente) => {
                    self.terminadas.insert(llamada.id.clone());
                    self.pendientes.push_back(Evento::IncidenteReportado { incidente });
                    return Ok(());
                }
                Err(error) => motivos.push(error),
            }
        }
        self.pedir_repetir(ErrorAdmision::Reintentos).map_err(|causa| RechazoExtraccion { causa, motivos })
    }
}
