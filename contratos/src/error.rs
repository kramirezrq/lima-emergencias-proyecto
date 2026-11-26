use thiserror::Error;

#[derive(Debug, Error)]
pub enum ErrorDeContrato {
    #[error("JSON inválido: {0}")]
    Json(#[from] serde_json::Error),
    #[error("doctrina incompleta: {0}")]
    DoctrinaIncompleta(String),
    #[error("mapa inconsistente: {0}")]
    MapaInconsistente(String),
    /// Un servicio externo (voz a texto o LLM) no respondió o no tiene respuesta para esa entrada.
    #[error("servicio externo: {0}")]
    Servicio(String),
}
