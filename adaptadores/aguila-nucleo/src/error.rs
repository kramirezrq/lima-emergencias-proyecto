use crate::comando::ErrorDeComando;
use lima_contratos::ErrorDeContrato;
use lima_simulador::ErrorDeSimulacion;
use thiserror::Error;

/// Errores de los casos de uso de Águila. El shell los entrega a la interfaz como texto.
#[derive(Debug, Error)]
pub enum ErrorDeAguila {
    #[error("sesión antigua: recarga el estado actual antes de actuar")]
    SesionAntigua,
    #[error("ejecución viva: {0}")]
    Ejecucion(#[from] lima_adaptadores_canales_tokio::ErrorDeEjecucion),
    #[error("configuración viva no soportada: {0}")]
    ConfiguracionViva(String),
    #[error("no existe el escenario «{0}»")]
    EscenarioDesconocido(String),
    #[error("el escenario «{nombre}» requiere agentes reales: {}", requiere.join(", "))]
    NoEjecutable { nombre: String, requiere: Vec<String> },
    #[error("no hay un escenario cargado")]
    SinEscenario,
    #[error("valor fuera de rango: {0}")]
    FueraDeRango(String),
    #[error("escenario «{nombre}» inválido: {fuente}")]
    EscenarioInvalido { nombre: String, fuente: serde_json::Error },
    #[error(transparent)]
    Contrato(#[from] ErrorDeContrato),
    #[error(transparent)]
    Simulacion(#[from] ErrorDeSimulacion),
    #[error(transparent)]
    Comando(#[from] ErrorDeComando),
}
