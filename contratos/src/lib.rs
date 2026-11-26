//! Contratos del sistema multiagente de emergencias de Lima.
//! Dominio puro: sin tokio, sin petgraph, sin LLM en las firmas.

pub mod agente;
pub mod dominio;
pub mod doctrina;
pub mod error;
pub mod evento;
pub mod ids;
pub mod mapa;
pub mod puertos;

pub use agente::{Agente, Contexto};
pub use doctrina::Doctrina;
pub use dominio::*;
pub use error::ErrorDeContrato;
pub use evento::{Emisor, Evento, Mensaje};
pub use ids::*;
pub use mapa::MapaDeLima;
