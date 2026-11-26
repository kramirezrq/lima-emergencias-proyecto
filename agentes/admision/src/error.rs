use thiserror::Error;

#[derive(Debug, Error, Clone, PartialEq, Eq)]
pub enum ErrorAdmision {
    #[error("identificador vacío o ya admitido")]
    Identificador,
    #[error("distrito no confirmado en el mapa")]
    Distrito,
    #[error("falta un nodo confirmado del mapa")]
    Nodo,
    #[error("datos de gravedad o emergencia fuera de doctrina")]
    Datos,
    #[error("doctrina inválida")]
    Doctrina,
    #[error("catálogo de vías inválido o fuera de límite")]
    Catalogo,
    #[error("vía/distrito no confirmados o nodo contradictorio")]
    Ubicacion,
    #[error("vía ambigua: pedir ubicación precisa")]
    UbicacionAmbigua,
    #[error("audio inválido: WAV PCM mono16kHz16bits, de5a20segundos, máximo2MiB")]
    Audio,
    #[error("repetir llamada: transcripción no disponible")]
    Transcripcion,
    #[error("repetir llamada: no se obtuvo un borrador válido en tres intentos")]
    Reintentos,
}
