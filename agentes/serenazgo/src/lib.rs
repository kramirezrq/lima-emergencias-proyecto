//! E4: rutas y patrullas sobre un territorio explícito, sin inferir fronteras.
mod acuerdo;
mod agente;
mod astar;
mod avisos;
mod cruces;
mod error;
mod fronteras;
mod grafo;
mod operacion;
mod recorrido;
mod reservas;
mod rutas;
mod servicio;
mod territorio;
mod validacion_orden;

pub use agente::Serenazgo;
pub use avisos::AvisoOrden;
pub use error::ErrorDeSerenazgo;
pub use fronteras::Vecino;
pub use rutas::RutasDelDistrito;
pub use territorio::Territorio;
