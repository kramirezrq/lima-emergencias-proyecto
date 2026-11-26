use thiserror::Error;

#[derive(Debug, Clone, Error, PartialEq)]
pub enum ErrorDeCobertura {
    #[error("mapa inválido: {0}")]
    MapaInvalido(String),
    #[error("se requiere al menos un sector explícito")]
    SinSectores,
    #[error("sector vacío o repetido: {0}")]
    SectorInvalido(String),
    #[error("nodo de sector inexistente: {0}")]
    NodoInexistente(u32),
    #[error("costo inválido de arista: {0}")]
    CostoInvalido(u32),
    #[error("zona repetida o incompatible con el mapa: {0}")]
    ZonaInvalida(u32),
    #[error("unidad repetida: {0}")]
    UnidadRepetida(String),
    #[error("la doctrina no tiene umbral para {0:?}")]
    SinUmbral(lima_contratos::Tipo),
    #[error("el tiempo máximo debe ser finito y no negativo")]
    TiempoInvalido,
}
