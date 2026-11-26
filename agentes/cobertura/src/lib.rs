//! Cobertura preventiva: presencia H1 o planificación greedy H3 configurada.
mod agente;
mod candidatos;
mod error;
mod estado;
mod planificador;
mod presencia;
mod red_vial;
mod rescate;
mod reservas;
mod sector;
mod seleccion;

pub use agente::Cobertura;
pub use error::ErrorDeCobertura;
pub use planificador::PlanificadorCobertura;
pub use sector::Sector;
pub use seleccion::PlanCobertura;
