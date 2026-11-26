//! Núcleo de Águila: los casos de uso de la consola del Comandante sin Tauri.
//!
//! El shell de escritorio (`adaptadores/aguila-tauri`) traduce cada comando IPC a una llamada de
//! este crate y reenvía los `Mensaje` a la interfaz. Aquí no hay lógica de pantalla: la interfaz
//! deriva su estado de los eventos y solo publica `PlanAprobado`, `PlanRechazado` y `PlanInvalidado`.

mod comando;
mod datos;
mod error;
mod escenarios;
mod mapa_geojson;
mod metricas;
mod reproductor;
mod sesion;
mod validacion_mapa;

pub use comando::{
    estados_de_planes, Comandante, Decision, ErrorDeComando, EstadoDePlan, PuertoComandante,
    ORIGEN_COMANDANTE,
};
pub use datos::Datos;
pub use error::ErrorDeAguila;
pub use escenarios::{Catalogo, FichaDeEscenario, INCLUIDOS};
pub use mapa_geojson::{capas_del_mapa, CapasDelMapa};
pub use metricas::{
    comparar_orden, llegadas_de, metricas_de, AtencionVista, ComparacionDeOrden,
    MetricasDeRespuesta, RespuestaDeIncidente, ResultadoDeOrden,
};
pub use reproductor::{correr, Reloj, Reproductor};
pub use sesion::{ClinicaEnMapa, ResumenDeEscenario, Sesion, UnidadEnMapa};
pub use validacion_mapa::{validar_mapa, RutaZonaClinica, ValidacionDelMapa};

mod catalogo_vivo;
mod clinicas_vivas;
mod composicion;
mod vivo;
mod vivo_control;
mod vivo_dto;
pub use catalogo_vivo::{buscar_vivo, fichas_vivas};
pub use vivo::SesionViva;
pub use vivo_dto::{ActualizacionViva, EstadoVivo, ResumenVivo};

mod perdida_gps;
