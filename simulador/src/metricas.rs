//! Métricas sobre el registro de una simulación.
//!
//! Tiempo de respuesta de un incidente: instante de su primera `UnidadAsignada` menos el de su
//! `IncidenteReportado`. Si llegan varias unidades cuenta solo la primera; un incidente sin
//! unidad asignada no aparece.

use lima_contratos::{Evento, IncidenteId, Mensaje};
use std::collections::BTreeMap;

pub fn tiempos_de_respuesta(registro: &[Mensaje]) -> BTreeMap<IncidenteId, f64> {
    let mut reportado: BTreeMap<IncidenteId, f64> = BTreeMap::new();
    let mut respuesta = BTreeMap::new();
    for mensaje in registro {
        match &mensaje.evento {
            Evento::IncidenteReportado { incidente } => {
                reportado.entry(incidente.id.clone()).or_insert(mensaje.t);
            }
            Evento::UnidadAsignada { incidente, .. } => {
                let Some(&inicio) = reportado.get(incidente) else { continue };
                respuesta.entry(incidente.clone()).or_insert(mensaje.t - inicio);
            }
            _ => {}
        }
    }
    respuesta
}

/// Media de los tiempos de respuesta, o `None` si ningún incidente recibió unidad.
pub fn tiempo_medio_s(registro: &[Mensaje]) -> Option<f64> {
    let tiempos = tiempos_de_respuesta(registro);
    if tiempos.is_empty() { return None; }
    Some(tiempos.values().sum::<f64>() / tiempos.len() as f64)
}
