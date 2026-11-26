use crate::{ErrorDeCobertura, PlanCobertura, PlanificadorCobertura, Sector};
use lima_contratos::{
    mapa::Zona, puertos::CoberturaPreventiva, Agente, AgenteId, Contexto, Evento, IncidenteId, MapaDeLima,
    Mensaje, Patrulla, Tipo, TipoUnidad, Unidad, UnidadId,
};
use std::collections::{BTreeMap, BTreeSet};

#[derive(Debug, Clone)]
pub struct Cobertura {
    pub(crate) unidades: BTreeMap<UnidadId, Unidad>,
    pub(crate) pendientes: BTreeMap<UnidadId, IncidenteId>,
    pub(crate) incidentes: BTreeMap<IncidenteId, lima_contratos::NodoId>,
    pub(crate) en_recorrido: BTreeSet<UnidadId>,
    pub(crate) ocupadas: BTreeMap<UnidadId, IncidenteId>,
    pub(crate) confirmadas: BTreeSet<UnidadId>,
    pub(crate) descartadas: BTreeSet<(UnidadId, IncidenteId)>,
    pub(crate) liberadas: BTreeSet<(UnidadId, IncidenteId)>,
    pub(crate) tipo: Tipo,
    pub(crate) planificador: Option<PlanificadorCobertura>,
    pub(crate) ultimo_plan: Option<PlanCobertura>,
    pub(crate) ultimo_error: Option<ErrorDeCobertura>,
    pub(crate) ultima: Option<Evento>,
    pub(crate) sucio: bool,
    pub(crate) mapa_anterior: Option<MapaDeLima>,
    pub(crate) umbral_anterior: Option<u32>,
}

impl Default for Cobertura {
    fn default() -> Self {
        Self {
            unidades: BTreeMap::new(),
            pendientes: BTreeMap::new(),
            incidentes: BTreeMap::new(),
            en_recorrido: BTreeSet::new(),
            ocupadas: BTreeMap::new(),
            liberadas: BTreeSet::new(),
            confirmadas: BTreeSet::new(),
            descartadas: BTreeSet::new(),
            tipo: Tipo::Rina,
            planificador: None,
            ultimo_plan: None,
            ultimo_error: None,
            ultima: None,
            sucio: true,
            mapa_anterior: None,
            umbral_anterior: None,
        }
    }
}

impl Cobertura {
    pub fn con_unidades(unidades: Vec<Unidad>) -> Self {
        let unidades = unidades
            .into_iter()
            .filter(|u| u.tipo == TipoUnidad::Serenazgo)
            .map(|u| (u.id.clone(), u))
            .collect();
        Self { unidades, ..Self::default() }
    }

    pub fn configurada(
        mapa: MapaDeLima,
        unidades: Vec<Unidad>,
        sectores: Vec<Sector>,
    ) -> Result<Self, ErrorDeCobertura> {
        let mut ids = BTreeSet::new();
        for unidad in &unidades {
            if !ids.insert(&unidad.id) {
                return Err(ErrorDeCobertura::UnidadRepetida(unidad.id.0.clone()));
            }
        }
        let planificador = PlanificadorCobertura::nuevo(mapa, sectores)?;
        Ok(Self { planificador: Some(planificador), ..Self::con_unidades(unidades) })
    }

    pub fn para_tipo(mut self, tipo: Tipo) -> Self {
        self.tipo = tipo;
        self.sucio = true;
        self
    }
    pub fn ultimo_plan(&self) -> Option<&PlanCobertura> {
        self.ultimo_plan.as_ref()
    }
    pub fn ultimo_error(&self) -> Option<&ErrorDeCobertura> {
        self.ultimo_error.as_ref()
    }

    pub fn evaluar(
        &self,
        zonas: &[Zona],
        unidades: &[Unidad],
        tmax_s: f64,
    ) -> Result<PlanCobertura, ErrorDeCobertura> {
        if !tmax_s.is_finite() || tmax_s < 0.0 {
            return Err(ErrorDeCobertura::TiempoInvalido);
        }
        let disponibles: Vec<_> = unidades
            .iter()
            .filter(|u| {
                !self.ocupadas.contains_key(&u.id)
                    && !self.en_recorrido.contains(&u.id)
                    && !self.pendientes.contains_key(&u.id)
            })
            .cloned()
            .collect();
        if let Some(planificador) = &self.planificador {
            planificador.planificar(zonas, &disponibles, tmax_s)
        } else {
            Ok(crate::presencia::plan_actual(&disponibles, zonas, tmax_s))
        }
    }
}

impl CoberturaPreventiva for Cobertura {
    fn cubrir(&self, zonas: &[Zona], unidades: &[Unidad], tmax_s: f64) -> Vec<Patrulla> {
        self.evaluar(zonas, unidades, tmax_s).map(|p| p.patrullas).unwrap_or_default()
    }
}

impl Agente for Cobertura {
    fn id(&self) -> AgenteId {
        AgenteId::nuevo("cobertura")
    }
    fn escucha(&self, evento: &Evento) -> bool {
        matches!(
            evento,
            Evento::IncidenteReportado { .. }
                | Evento::UnidadEn { .. }
                | Evento::PatrullaAsignada { .. }
                | Evento::UnidadAsignada { .. }
                | Evento::CalleCerrada { .. }
                | Evento::CalleReabierta { .. }
        )
    }

    fn manejar(&mut self, entrada: &Mensaje, ctx: &Contexto) -> Vec<Evento> {
        let cambio = match &entrada.evento {
            Evento::UnidadEn { unidad, nodo, restante_m } => self.posicion(unidad, *nodo, *restante_m, ctx),
            Evento::PatrullaAsignada { unidad, incidente } => {
                if ctx.doctrina.reglas.requiere_aprobacion {
                    self.reservar(unidad, incidente)
                } else {
                    self.confirmar_orden(unidad, incidente)
                }
            }
            Evento::UnidadAsignada { unidad, incidente, .. } => self.orden_pendiente(unidad, incidente),
            Evento::CalleCerrada { arista, .. } => self.calle(*arista, false),
            Evento::CalleReabierta { arista } => self.calle(*arista, true),
            Evento::IncidenteReportado { incidente } => {
                self.incidentes.insert(incidente.id.clone(), incidente.nodo);
                true
            }
            _ => false,
        };
        if !cambio {
            return Vec::new();
        }
        self.sucio = true;
        self.publicar(ctx)
    }

    fn al_tick(&mut self, ctx: &Contexto) -> Vec<Evento> {
        self.publicar(ctx)
    }
}
