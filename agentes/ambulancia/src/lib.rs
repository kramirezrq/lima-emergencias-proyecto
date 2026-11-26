//! E1. Una instancia representa una ambulancia y recibe eventos del núcleo.
mod eventos;
mod ruta;
mod servicio;
mod viaje;
use eventos::AsignacionPendiente;
use lima_contratos::*;
pub use ruta::AEstrella;
use std::collections::HashMap;
use viaje::Viaje;

#[derive(Debug, thiserror::Error)]
pub enum ErrorAmbulancia {
    #[error("no existe el incidente recibido")]
    IncidenteDesconocido,
    #[error("el destino no tiene una ruta válida")]
    SinRuta,
}

#[derive(PartialEq, Debug)]
enum Etapa {
    Libre,
    Herido,
    EsperaCama,
    Clinica,
    Averiada,
}

pub struct Ambulancia {
    unidad: UnidadId,
    nodo: NodoId,
    incidentes: HashMap<IncidenteId, Incidente>,
    incidente: Option<Incidente>,
    tipo: Option<TipoAmbulancia>,
    plan: Option<PlanId>,
    etapa: Etapa,
    viaje: Option<Viaje>,
    reserva: Option<ClinicaId>,
    confirmadas: Vec<ClinicaId>,
    ultima_posicion_s: f64,
    /// Médico regulador simulado: acepta la clínica que reservó E9 sin esperar a nadie.
    regulador_automatico: bool,
    /// Orden de asignación que llegó antes que el reporte de su incidente.
    pendiente: Option<AsignacionPendiente>,
}
impl Default for Ambulancia {
    fn default() -> Self {
        Self::nueva("AMB-01", NodoId(0))
    }
}
impl Ambulancia {
    pub fn nueva(id: &str, nodo: NodoId) -> Self {
        Self {
            unidad: UnidadId::nuevo(id),
            nodo,
            incidentes: HashMap::new(),
            incidente: None,
            tipo: None,
            plan: None,
            etapa: Etapa::Libre,
            viaje: None,
            reserva: None,
            confirmadas: Vec::new(),
            ultima_posicion_s: f64::NEG_INFINITY,
            regulador_automatico: true,
            pendiente: None,
        }
    }
    /// La ambulancia que describe una unidad del escenario (su id y su nodo de partida).
    pub fn desde_unidad(unidad: &Unidad) -> Self {
        Self::nueva(&unidad.id.0, unidad.nodo)
    }
    /// Una ambulancia por cada unidad de tipo ambulancia, lista para registrar en el simulador.
    pub fn flota(unidades: &[Unidad]) -> Vec<Self> {
        let ambulancias = unidades.iter().filter(|u| u.tipo == TipoUnidad::Ambulancia);
        ambulancias.map(Self::desde_unidad).collect()
    }
    /// El médico regulador es una persona (o una prueba) que llama a `confirmar_destino`.
    pub fn con_confirmacion_manual(mut self) -> Self {
        self.regulador_automatico = false;
        self
    }
    pub fn tipo_ambulancia(&self) -> Option<TipoAmbulancia> {
        self.tipo
    }
    /// El médico regulador (real o simulado) confirma el destino reservado.
    /// Es un punto de integración local, pues el núcleo aún no tiene ese evento.
    pub fn confirmar_destino(&mut self, clinica: ClinicaId) {
        if self.incidente.is_some() && !self.confirmadas.contains(&clinica) {
            self.confirmadas.push(clinica);
        }
    }
    pub fn averiar(&mut self, causa: String) -> Vec<Evento> {
        if self.etapa == Etapa::Averiada {
            return Vec::new();
        }
        self.etapa = Etapa::Averiada;
        self.viaje = None;
        vec![Evento::UnidadAveriada { unidad: self.unidad.clone(), causa }]
    }
}
impl Agente for Ambulancia {
    fn id(&self) -> AgenteId {
        AgenteId::nuevo(&self.unidad.0)
    }
    fn escucha(&self, e: &Evento) -> bool {
        matches!(
            e,
            Evento::IncidenteReportado { .. }
                | Evento::UnidadAsignada { .. }
                | Evento::CamaReservada { .. }
                | Evento::CamasDisponibles { .. }
                | Evento::Derivacion { .. }
                | Evento::CalleCerrada { .. }
                | Evento::CalleReabierta { .. }
                | Evento::PlanInvalidado { .. }
                | Evento::UnidadAveriada { .. }
        )
    }
    fn manejar(&mut self, entrada: &Mensaje, ctx: &Contexto) -> Vec<Evento> {
        match &entrada.evento {
            Evento::IncidenteReportado { incidente } => self.al_incidente(incidente, ctx),
            Evento::UnidadAsignada { unidad, incidente, tipo_ambulancia, plan_id, .. }
                if unidad == &self.unidad =>
            {
                let orden = AsignacionPendiente {
                    incidente: incidente.clone(),
                    tipo: *tipo_ambulancia,
                    plan: *plan_id,
                };
                self.al_asignar(orden, ctx);
            }
            // E9 responde con el incidente: así cada ambulancia filtra su reserva.
            Evento::CamaReservada { clinica, incidente, .. } => self.al_reservar(clinica, incidente),
            // Derivacion no identifica al paciente: sólo motiva reiterar nuestro pedido.
            // E9 confirma por incidente; nunca adoptamos el destino de una derivación ajena.
            Evento::Derivacion { de, a, .. } => return self.al_derivar(de, a, ctx),
            Evento::PlanInvalidado { plan_id, .. } => self.al_invalidar(*plan_id),
            Evento::UnidadAveriada { unidad, .. } if unidad == &self.unidad => {
                self.viaje = None;
                self.etapa = Etapa::Averiada;
            }
            _ => {} // Los cierres no cambian la ruta de la ambulancia.
        }
        Vec::new()
    }
    fn al_tick(&mut self, ctx: &Contexto) -> Vec<Evento> {
        let mut salida = self.avanzar(ctx);
        if self.viaje.is_none()
            && self.etapa != Etapa::Averiada
            && self.ultima_posicion_s.is_finite()
            && ctx.ahora_s - self.ultima_posicion_s >= ctx.doctrina.enlace.silencio_max_s / 2.0
        {
            self.ultima_posicion_s = ctx.ahora_s;
            salida.push(Evento::UnidadEn {
                unidad: self.unidad.clone(),
                nodo: self.nodo,
                restante_m: 0.0,
            });
        }
        salida
    }
}
