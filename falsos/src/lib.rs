//! Agentes de mentira para probar un agente real sin esperar a los demás equipos.
//! Cada falso hace lo mínimo que el contrato promete.

mod clinica_falsa;
mod priorizadores;
mod triaje_falso;
mod unidad_falsa;
mod voz_y_radio_grabadas;

pub use clinica_falsa::ClinicaFalsa;
pub use triaje_falso::TriajeFalso;
pub use unidad_falsa::UnidadFalsa;
pub use voz_y_radio_grabadas::{InterpreteGrabado, TranscriptorGrabado};
pub use priorizadores::{PriorizadorFifo, PriorizadorPorGravedad};
