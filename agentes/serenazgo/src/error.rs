use thiserror::Error;

#[derive(Debug, Error, PartialEq, Eq)]
pub enum ErrorDeSerenazgo {
    #[error("vecino o provincia inválidos; no se amplía el territorio")]
    VecinoInvalido,
    #[error("el territorio requiere distrito y nodos explícitos")]
    TerritorioVacio,
    #[error("nodo {0} inexistente")]
    NodoInexistente(u32),
    #[error("nodo {0} fuera del territorio autorizado")]
    NodoNoAutorizado(u32),
    #[error("costo inválido en la arista {0}")]
    CostoInvalido(u32),
    #[error("la suma de costos no es finita")]
    CostoAcumuladoInvalido,
    #[error("cadena de predecesores inconsistente")]
    CadenaInconsistente,
}
