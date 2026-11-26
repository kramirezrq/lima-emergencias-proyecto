//! E5 simulado: reparte las ambulancias libres entre los incidentes pendientes.
//!
//! No usa flujo máximo: es una referencia mínima para probar agentes reales sin esperar a E5.
//! Hace lo que promete el contrato: atiende primero lo más grave, deja libre la reserva de la
//! doctrina y no emite `UnidadAsignada` hasta que el plan esté aprobado.
//! Supuesto propio, para que cuadren los escenarios del profesor: la reserva solo se libera
//! ante un riesgo vital (gravedad 5), así una única ambulancia sí atiende un caso crítico.
use crate::cercania::mas_cercana;
use lima_contratos::{
    Agente, AgenteId, Asignacion, Contexto, Evento, Faltante, Incidente, IncidenteId, Mensaje,
    Plan, PlanId, TipoAmbulancia, TipoUnidad, Unidad,
};
use std::collections::HashMap;

/// Una unidad con el incidente que se le propone y el tipo de ambulancia que corresponde.
struct Propuesta {
    unidad: Unidad,
    incidente: Incidente,
    tipo: Option<TipoAmbulancia>,
}

pub struct DespachadorSimulado {
    libres: Vec<Unidad>,
    pendientes: Vec<Incidente>,
    prioridad: HashMap<IncidenteId, f32>,
    esperando_aprobacion: HashMap<PlanId, Vec<Propuesta>>,
    siguiente_plan: u32,
}

impl DespachadorSimulado {
    /// Solo cuenta las unidades de tipo ambulancia; las demás las atenderían otros despachadores.
    pub fn nuevo(unidades: &[Unidad]) -> Self {
        let ambulancias = unidades.iter().filter(|u| u.tipo == TipoUnidad::Ambulancia);
        Self {
            libres: ambulancias.cloned().collect(),
            pendientes: Vec::new(),
            prioridad: HashMap::new(),
            esperando_aprobacion: HashMap::new(),
            siguiente_plan: 1,
        }
    }

    fn prioridad_de(&self, incidente: &Incidente) -> f32 {
        let por_gravedad = f32::from(incidente.gravedad) / 5.0;
        self.prioridad
            .get(&incidente.id)
            .copied()
            .unwrap_or(por_gravedad)
    }

    /// Ambulancias que la doctrina manda dejar libres.
    fn reserva(ctx: &Contexto) -> usize {
        let reserva = &ctx.doctrina.reglas.reserva_minima;
        usize::from(reserva.get(&TipoUnidad::Ambulancia).copied().unwrap_or(0))
    }

    /// Asigna una unidad a cada incidente, el más grave primero, hasta agotar las asignables.
    /// Devuelve las propuestas y los incidentes que no alcanzaron.
    fn repartir(&mut self, ctx: &Contexto) -> (Vec<Propuesta>, Vec<Incidente>) {
        let reserva = Self::reserva(ctx);
        let mut orden = std::mem::take(&mut self.pendientes);
        orden.sort_by(|a, b| self.prioridad_de(b).total_cmp(&self.prioridad_de(a)));
        let (mut propuestas, mut sin_unidad) = (Vec::new(), Vec::new());
        for incidente in orden {
            let cercana = mas_cercana(&self.libres, incidente.nodo, ctx);
            // Supuesto de este simulado: solo un riesgo vital (gravedad 5) usa la reserva.
            let apartada = if incidente.gravedad >= 5 { 0 } else { reserva };
            let Some(i) = cercana.filter(|_| self.libres.len() > apartada) else {
                sin_unidad.push(incidente);
                continue;
            };
            let unidad = self.libres.remove(i);
            let tipo = ctx
                .doctrina
                .ambulancia_para(&incidente)
                .or(unidad.tipo_ambulancia);
            propuestas.push(Propuesta {
                unidad,
                incidente,
                tipo,
            });
        }
        (propuestas, sin_unidad)
    }

    /// Arma el `PlanPropuesto` y deja las propuestas esperando la aprobación.
    fn armar(&mut self, propuestas: Vec<Propuesta>, sin_unidad: &[Incidente]) -> Evento {
        let plan_id = PlanId(self.siguiente_plan);
        self.siguiente_plan += 1;
        let asignaciones: Vec<Asignacion> = propuestas
            .iter()
            .map(|p| Asignacion {
                unidad: p.unidad.id.clone(),
                incidente: p.incidente.id.clone(),
                tipo_ambulancia: p.tipo,
            })
            .collect();
        let deficit: Vec<Faltante> = sin_unidad
            .iter()
            .map(|i| Faltante {
                incidente: i.id.clone(),
                tipo: TipoUnidad::Ambulancia,
                faltan: 1,
            })
            .collect();
        let flujo = asignaciones.len() as u32;
        let demanda_total = flujo + deficit.len() as u32;
        self.esperando_aprobacion.insert(plan_id, propuestas);
        Evento::PlanPropuesto {
            plan: Plan {
                plan_id,
                asignaciones,
                flujo,
                demanda_total,
                deficit,
            },
        }
    }

    fn plan_nuevo(&mut self, ctx: &Contexto) -> Option<Evento> {
        let (propuestas, sin_unidad) = self.repartir(ctx);
        let plan = (!propuestas.is_empty()).then(|| self.armar(propuestas, &sin_unidad));
        self.pendientes = sin_unidad; // Lo que no alcanzó se reintenta en el siguiente tick.
        plan
    }

    /// El plan se aprobó: ahora sí se asigna cada ambulancia.
    fn asignar(&mut self, plan_id: PlanId) -> Vec<Evento> {
        let Some(propuestas) = self.esperando_aprobacion.remove(&plan_id) else {
            return Vec::new();
        };
        let asignada = |p: Propuesta| Evento::UnidadAsignada {
            unidad: p.unidad.id,
            incidente: p.incidente.id,
            plan_id: Some(plan_id),
            destino: None,
            tipo_ambulancia: p.tipo,
        };
        propuestas.into_iter().map(asignada).collect()
    }

    /// El plan se rechazó: las unidades y los incidentes vuelven a la cola para proponer otro.
    fn devolver(&mut self, plan_id: PlanId) {
        let Some(propuestas) = self.esperando_aprobacion.remove(&plan_id) else {
            return;
        };
        for p in propuestas {
            self.libres.push(p.unidad);
            self.pendientes.push(p.incidente);
        }
    }
}

impl Agente for DespachadorSimulado {
    fn id(&self) -> AgenteId {
        AgenteId::nuevo("despachador-simulado")
    }

    fn escucha(&self, evento: &Evento) -> bool {
        matches!(
            evento,
            Evento::IncidenteReportado { .. }
                | Evento::PrioridadIncidente { .. }
                | Evento::PlanAprobado { .. }
                | Evento::PlanRechazado { .. }
                | Evento::UnidadAveriada { .. }
        )
    }

    fn manejar(&mut self, entrada: &Mensaje, ctx: &Contexto) -> Vec<Evento> {
        match &entrada.evento {
            Evento::IncidenteReportado { incidente } => {
                let pide = ctx
                    .doctrina
                    .demanda_para(incidente)
                    .contains_key(&TipoUnidad::Ambulancia);
                if pide {
                    self.pendientes.push(incidente.clone());
                }
            }
            Evento::PrioridadIncidente { id, prioridad, .. } => {
                self.prioridad.insert(id.clone(), *prioridad);
            }
            Evento::PlanAprobado { plan_id } => return self.asignar(*plan_id),
            Evento::PlanRechazado { plan_id, .. } => self.devolver(*plan_id),
            Evento::UnidadAveriada { unidad, .. } => self.libres.retain(|u| &u.id != unidad),
            _ => {}
        }
        Vec::new()
    }

    fn al_tick(&mut self, ctx: &Contexto) -> Vec<Evento> {
        self.plan_nuevo(ctx).into_iter().collect()
    }
}
