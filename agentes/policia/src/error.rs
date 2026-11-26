use thiserror::Error;

#[derive(Debug, Error, Clone, PartialEq)]
pub enum ErrorDeRuta {
    #[error("el nodo {0} no existe en el mapa")]
    NodoInexistente(u32),
    #[error("no hay camino abierto entre {0} y {1}")]
    SinCamino(u32, u32),
}

#[derive(Debug, Error, Clone, PartialEq)]
pub enum ErrorDeTransito {
    #[error("factor de peso inválido: {0} (debe ser finito y mayor o igual que 1)")]
    FactorInvalido(f64),
}
