use crate::{Reloj, ResumenDeEscenario};
use lima_contratos::Mensaje;
use serde::Serialize;

#[derive(Debug, Clone, Serialize)]
pub struct ResumenVivo {
    #[serde(flatten)]
    pub escenario: ResumenDeEscenario,
    pub sesion_id: String,
    pub modo: &'static str,
    pub agentes: Vec<String>,
    pub decisiones_omitidas: usize,
}

/// El cursor deduplica eventos; la revisión ordena también mutaciones sin eventos (pausa/velocidad).
#[derive(Debug, Clone, Serialize)]
pub struct ActualizacionViva {
    pub sesion_id: String,
    pub revision: u64,
    pub desde: usize,
    pub mensajes: Vec<Mensaje>,
    pub reloj: Reloj,
}

#[derive(Debug, Clone, Serialize)]
pub struct EstadoVivo {
    pub fallada: bool,
    pub resumen: ResumenVivo,
    pub emitidos: Vec<Mensaje>,
    pub reloj: Reloj,
    pub revision: u64,
}
