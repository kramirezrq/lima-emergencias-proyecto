//! Calidad del aviso de cierre según quién lo emite.
use lima_contratos::Emisor;

/// Latencia (s) y confiabilidad (0 a 1) con que se conoce un cierre de ese emisor.
///
/// SUPUESTO: solo los valores de MML salen del ejemplo del documento del curso (45 s y 0,9).
/// Los demás son una propuesta del equipo y esperan confirmación del profesor.
pub fn calidad_del_aviso(emisor: Emisor) -> (f64, f32) {
    match emisor {
        Emisor::Mml => (45.0, 0.9),
        Emisor::Atu => (60.0, 0.85),
        Emisor::Pnp => (20.0, 0.95),
        Emisor::Distrito => (30.0, 0.8),
    }
}
