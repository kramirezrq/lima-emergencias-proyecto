//! E8: audio validado a incidente. No escucha eventos de unidades ni aprueba planes.
mod admision;
mod audio;
mod cuadra;
pub mod direccion_http;
mod error;
pub mod extraccion;
mod geolocalizacion;
mod localizado;
pub mod modelo;
pub mod transcripcion;
mod validacion;
mod wav;
pub mod wer;

pub use admision::{Admision, Llamada};
pub use error::ErrorAdmision;

pub use geolocalizacion::{CatalogoVias, DireccionConocida};
pub use localizado::Extractores;

pub mod voz_http;

/// Sólo formato/límite del contenedor; no mide WER ni calidad de voz.
pub fn validar_audio_pcm(audio: &[u8]) -> bool {
    wav::valido(audio)
}
