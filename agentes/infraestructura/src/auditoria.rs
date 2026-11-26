//! Auditoría de un registro, en el orden causal en que lo deja el simulador o el ejecutor `tokio`
//! (no en el orden canónico de `ordenar_canonico`, que reordena por origen):
//! - todo `CalleCerrada` necesita una `OrdenCierre` de esa calle recibida mientras estaba abierta;
//! - una calle ya cerrada no se vuelve a cerrar sin reabrirse antes;
//! - todo `CalleReabierta` necesita un cierre vigente.
//!
//! Una orden sobre una calle ya cerrada solo prorroga ese cierre: no autoriza un cierre posterior.
use crate::error::ErrorDeCalles;
use lima_contratos::{Evento, Mensaje};
use std::collections::HashSet;

/// Recorre el registro en orden y devuelve el primer cierre o reapertura sin sustento.
pub fn auditar(registro: &[Mensaje]) -> Result<(), ErrorDeCalles> {
    let mut ordenadas = HashSet::new();
    let mut cerradas = HashSet::new();
    for mensaje in registro {
        match &mensaje.evento {
            Evento::OrdenCierre { arista, .. } if !cerradas.contains(arista) => {
                ordenadas.insert(*arista);
            }
            Evento::CalleCerrada { arista, .. } if cerradas.contains(arista) => {
                return Err(ErrorDeCalles::CierreDuplicado(arista.0));
            }
            Evento::CalleCerrada { arista, .. } => {
                if !ordenadas.remove(arista) {
                    return Err(ErrorDeCalles::CierreSinOrden(arista.0));
                }
                cerradas.insert(*arista);
            }
            Evento::CalleReabierta { arista } if !cerradas.remove(arista) => {
                return Err(ErrorDeCalles::ReaperturaSinCierre(arista.0));
            }
            _ => {}
        }
    }
    Ok(())
}
