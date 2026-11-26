//! Métricas del Hito 0 para la pantalla de métricas.

use crate::error::ErrorDeAguila;
use lima_contratos::puertos::PriorizadorDeIncidentes;
use lima_contratos::{Evento, Mensaje};
use lima_falsos::{PriorizadorFifo, PriorizadorPorGravedad};
use lima_simulador::{atender, resumir, tiempos_de_respuesta, Escenario, Llegada};
use serde::Serialize;

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct RespuestaDeIncidente {
    pub incidente: String,
    pub respuesta_s: f64,
}

/// Tiempo de respuesta por incidente (primera `UnidadAsignada` menos `IncidenteReportado`) y su media.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct MetricasDeRespuesta {
    pub por_incidente: Vec<RespuestaDeIncidente>,
    pub media_s: Option<f64>,
    pub incidentes_reportados: usize,
}

pub fn metricas_de(registro: &[Mensaje]) -> MetricasDeRespuesta {
    let tiempos = tiempos_de_respuesta(registro);
    let por_incidente: Vec<RespuestaDeIncidente> = tiempos
        .iter()
        .map(|(id, &respuesta_s)| RespuestaDeIncidente { incidente: id.0.clone(), respuesta_s })
        .collect();
    let media_s = (!por_incidente.is_empty())
        .then(|| por_incidente.iter().map(|r| r.respuesta_s).sum::<f64>() / por_incidente.len() as f64);
    let incidentes_reportados = registro.iter().filter(|m| matches!(m.evento, Evento::IncidenteReportado { .. })).count();
    MetricasDeRespuesta { por_incidente, media_s, incidentes_reportados }
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct AtencionVista {
    pub incidente: String,
    pub gravedad: u8,
    pub espera_s: f64,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct ResultadoDeOrden {
    pub espera_media_s: f64,
    pub espera_ponderada_s: f64,
    pub atenciones: Vec<AtencionVista>,
}

/// FIFO frente a mayor gravedad primero sobre las mismas llegadas.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct ComparacionDeOrden {
    pub unidades: usize,
    pub servicio_s: f64,
    pub incidentes: usize,
    pub fifo: ResultadoDeOrden,
    pub por_gravedad: ResultadoDeOrden,
}

/// Las llegadas de un escenario: cada `IncidenteReportado` de sus entradas. Vale para los 15.
pub fn llegadas_de(escenario: &Escenario) -> Vec<Llegada> {
    escenario
        .entradas
        .iter()
        .filter_map(|m| match &m.evento {
            Evento::IncidenteReportado { incidente } => Some(Llegada { t: m.t, incidente: incidente.clone() }),
            _ => None,
        })
        .collect()
}

pub fn comparar_orden(llegadas: &[Llegada], unidades: usize, servicio_s: f64) -> Result<ComparacionDeOrden, ErrorDeAguila> {
    if unidades == 0 { return Err(ErrorDeAguila::FueraDeRango("hace falta al menos una unidad".into())); }
    if !(servicio_s.is_finite() && servicio_s > 0.0) {
        return Err(ErrorDeAguila::FueraDeRango(format!("servicio_s {servicio_s}; debe ser mayor que 0")));
    }
    if llegadas.is_empty() { return Err(ErrorDeAguila::FueraDeRango("el escenario no tiene incidentes".into())); }
    Ok(ComparacionDeOrden {
        unidades,
        servicio_s,
        incidentes: llegadas.len(),
        fifo: resultado(llegadas, unidades, servicio_s, &PriorizadorFifo),
        por_gravedad: resultado(llegadas, unidades, servicio_s, &PriorizadorPorGravedad),
    })
}

fn resultado(llegadas: &[Llegada], unidades: usize, servicio_s: f64, orden: &dyn PriorizadorDeIncidentes) -> ResultadoDeOrden {
    let atenciones = atender(llegadas, unidades, servicio_s, orden);
    let resumen = resumir(&atenciones);
    ResultadoDeOrden {
        espera_media_s: resumen.as_ref().map_or(0.0, |r| r.espera_media_s),
        espera_ponderada_s: resumen.as_ref().map_or(0.0, |r| r.espera_ponderada_s),
        atenciones: atenciones
            .into_iter()
            .map(|a| AtencionVista { incidente: a.incidente.0, gravedad: a.gravedad, espera_s: a.espera_s })
            .collect(),
    }
}
