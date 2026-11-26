use thiserror::Error;

#[derive(Debug, Error)]
pub enum ErrorDeEjecucion {
    #[error("configuración o tiempo virtual inválido: {0}")]
    TiempoInvalido(String),
    #[error("la sesión está cerrada o falló")]
    SesionCerrada,
    #[error("un agente no respondió dentro del plazo de seguridad")]
    SinRespuesta,
    #[error("se superaron {0} mensajes: probable bucle de eventos")]
    Desbordado(usize),
    #[error("la tarea del agente «{0}» terminó antes de tiempo (¿pánico?)")]
    AgenteCaido(String),
    #[error("no se pudo serializar un mensaje para ordenarlo: {0}")]
    Serializacion(#[from] serde_json::Error),
}
