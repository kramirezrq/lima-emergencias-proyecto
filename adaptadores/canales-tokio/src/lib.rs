//! Ejecutor `tokio` de referencia (Hito 4): cada `Box<dyn Agente + Send>` corre en su tarea,
//! con una bandeja de entrada acotada, y un bus entrega los eventos publicados.
//!
//! El reloj es virtual: el ejecutor emite los ticks y fija `ahora_s`; el bus no avanza al
//! siguiente instante hasta que todos los agentes terminaron el actual. Así el resultado no
//! depende del reloj del sistema ni de la velocidad de las tareas.

mod bus;
mod ejecutor;
mod error;
mod orden;
mod tarea;
mod vivo;

pub use ejecutor::{Configuracion, Ejecutor};
pub use error::ErrorDeEjecucion;
pub use orden::ordenar_canonico;

pub use vivo::EjecucionViva;
