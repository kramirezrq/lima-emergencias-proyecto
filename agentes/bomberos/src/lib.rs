//! E2: unidades de Bomberos y observador de déficit con flota explícita.
mod actor;
mod asignacion;
mod averias;
mod busqueda;
mod configuracion;
mod control;
mod disponibilidad;
mod error;
mod grafo_rutas;
mod movimiento;
mod planes;
pub mod rutas;
mod servicio;
mod viaje;

pub use actor::Bomberos;
pub use control::EstadoFlota;
pub use error::ErrorBomberos;
pub use rutas::PlanificadorBomberos;
