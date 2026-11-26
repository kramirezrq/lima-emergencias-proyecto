//! Errores tipados de E9. `manejar` devuelve eventos, así que un error no se propaga:
//! se registra con `tracing::warn!` y el agente no publica nada inventado.
use lima_contratos::{CamaId, ClinicaId};
use thiserror::Error;

#[derive(Debug, Error, PartialEq, Eq)]
pub enum ErrorDeClinicas {
    #[error("la clínica {0} no está en la red")]
    ClinicaDesconocida(ClinicaId),
    #[error("la cama {0} no existe")]
    CamaInexistente(CamaId),
    #[error("la cama {0} ya estaba libre")]
    CamaYaLibre(CamaId),
    #[error("el mapa no trae clínicas")]
    RedVacia,
}
