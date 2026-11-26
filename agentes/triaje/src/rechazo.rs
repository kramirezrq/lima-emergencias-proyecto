use lima_contratos::{IncidenteId, Plan, PlanId};
use std::collections::{BTreeMap, BTreeSet};

#[derive(Default)]
pub(crate) struct RevisionDePlanes {
    vigente: Option<(PlanId, BTreeSet<IncidenteId>)>,
    mayor: u64,
    veces: BTreeMap<IncidenteId, u32>,
}
impl RevisionDePlanes {
    pub fn propuesto(&mut self, plan: &Plan) {
        if plan.plan_id.0 == 0 || u64::from(plan.plan_id.0) <= self.mayor {
            return;
        }
        self.mayor = u64::from(plan.plan_id.0);
        self.vigente = Some((plan.plan_id, plan.asignaciones.iter().map(|a| a.incidente.clone()).collect()));
    }
    pub fn aprobar(&mut self, id: PlanId) {
        if self.vigente.as_ref().is_some_and(|(actual, _)| *actual == id) {
            self.vigente = None;
        }
    }
    pub fn rechazar(&mut self, id: PlanId) -> bool {
        if !self.vigente.as_ref().is_some_and(|(actual, _)| *actual == id) {
            return false;
        }
        let (_, incidentes) = self.vigente.take().expect("plan vigente comprobado");
        for i in incidentes {
            let n = self.veces.entry(i).or_default();
            *n = n.saturating_add(1);
        }
        true
    }
    pub fn veces(&self, id: &IncidenteId) -> u32 {
        self.veces.get(id).copied().unwrap_or(0)
    }
}
