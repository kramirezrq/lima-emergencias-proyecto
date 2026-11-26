use lima_contratos::{ErrorDeContrato, UnidadId};

#[derive(Debug, thiserror::Error)]
pub enum ErrorDespacho {
    #[error("doctrina inválida: {0}")]
    Doctrina(#[from] ErrorDeContrato),
    #[error("unidad duplicada en la flota: {0}")]
    UnidadDuplicada(UnidadId),
    #[error("identificador de unidad vacío")]
    UnidadSinId,
    #[error("se agotaron los identificadores de plan")]
    PlanesAgotados,
}
