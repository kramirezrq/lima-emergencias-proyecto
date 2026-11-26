use thiserror::Error;

#[derive(Debug, Clone, Error, PartialEq)]
pub enum ErrorBomberos {
    #[error("el plan{0} ya fue invalidado")]
    PlanInvalidado(u32),
    #[error("configuración duplicada o incompatible: {0}")]
    Configuracion(String),
    #[error("doctrina inválida: {0}")]
    Doctrina(String),
    #[error("indisponibilidad fuera del intervalo [0,1]")]
    TasaInvalida,
    #[error("control de flota no disponible")]
    ControlNoDisponible,
    #[error("unidad desconocida: {0}")]
    UnidadDesconocida(String),
    #[error("incidente desconocido: {0}")]
    IncidenteDesconocido(String),
    #[error("la unidad está indisponible: {0}")]
    UnidadIndisponible(String),
    #[error("la unidad ya atiende otro incidente: {0}")]
    UnidadOcupada(String),
    #[error("el observador no es una unidad de campo")]
    SinUnidad,
    #[error("el incidente no solicita bomberos")]
    SinDemanda,
    #[error("la demanda ya está cubierta por órdenes aceptadas")]
    DemandaCompleta,
    #[error("nodo inexistente: {0}")]
    NodoInexistente(u32),
    #[error("mapa inconsistente: {0}")]
    Mapa(String),
    #[error("costo inválido de arista: {0}")]
    CostoInvalido(u32),
    #[error("no hay camino al incidente")]
    SinRuta,
    #[error("ruta o tiempo de simulación inválido")]
    RutaInvalida,
}
