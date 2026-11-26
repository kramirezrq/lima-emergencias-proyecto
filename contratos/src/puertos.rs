use crate::dominio::*;
use crate::error::ErrorDeContrato;
use crate::ids::*;
use crate::mapa::{MapaDeLima, Zona};
use std::future::Future;

/// E1 a E4: A*. Devuelve `None` si el destino es inalcanzable (por ejemplo, calles cerradas).
pub trait PlanificadorDeRuta {
    fn ruta(&self, mapa: &MapaDeLima, de: NodoId, a: NodoId) -> Option<Ruta>;
}

/// E5: flujo máximo con demandas por tipo.
pub trait Asignador {
    fn asignar(&self, incidentes: &[Incidente], libres: &[Unidad]) -> Plan;
}

/// E6: prioridad de cada incidente de la cola. Devuelve los ids en orden de atención.
pub trait PriorizadorDeIncidentes {
    fn priorizar(&self, cola: &[Incidente]) -> Vec<(IncidenteId, f32)>;
}

/// E4: ubicación preventiva de unidades.
pub trait CoberturaPreventiva {
    fn cubrir(&self, zonas: &[Zona], unidades: &[Unidad], tmax_s: f64) -> Vec<Patrulla>;
}

/// E9: camas de una clínica con reserva atómica.
pub trait AlmacenDeCamas {
    /// `false` si no queda cama de esa especialidad.
    fn reservar(&mut self, especialidad: Especialidad) -> bool;
    fn libres(&self) -> Libres;
}

/// E8: voz a texto (Groq o Parakeet). Quien lo implemente puede escribir `async fn`.
pub trait TranscriptorDeVoz {
    fn transcribir(&self, audio: &[u8]) -> impl Future<Output = Result<String, ErrorDeContrato>> + Send;
}

/// E10: texto de radio a reporte con LLM. Devuelve el borrador: el lugar sigue siendo texto y la
/// confianza aún no se compara con `enlace.confianza_min`; eso lo hace E10 en código.
pub trait InterpreteDeRadio {
    fn interpretar(&self, texto: &str) -> impl Future<Output = Result<ReporteBorrador, ErrorDeContrato>> + Send;
}

/// E8: texto a incidente con LLM; la salida se valida con tipos antes de usarse.
pub trait ExtractorDeIncidente {
    fn extraer(&self, texto: &str) -> impl Future<Output = Result<IncidenteBorrador, ErrorDeContrato>> + Send;
}
