use crate::Despachador;
use lima_contratos::*;

impl Despachador {
    pub(crate) fn gestionar_plan(
        &mut self,
        e: &Evento,
        ctx: &Contexto,
        salida: &mut Vec<Evento>,
    ) -> bool {
        match e {
            Evento::PlanAprobado { plan_id } => {
                salida.extend(self.aprobar(*plan_id, ctx));
                true
            }
            Evento::PlanRechazado { plan_id, .. } => {
                if !self
                    .candidato
                    .as_ref()
                    .is_some_and(|p| p.plan_id == *plan_id)
                {
                    return true;
                }
                self.candidato = None;
                self.ultima_propuesta = None;
                false
            }
            Evento::PlanInvalidado { plan_id, .. } => {
                if self.aprobados.contains_key(plan_id)
                    && !ctx.doctrina.reglas.permitir_invalidar_plan_aprobado
                {
                    return true;
                }
                !self.invalidar(*plan_id, salida, false)
            }
            _ => false,
        }
    }

    pub(crate) fn invalidar(
        &mut self,
        id: PlanId,
        salida: &mut Vec<Evento>,
        anunciar: bool,
    ) -> bool {
        let pendiente = self.candidato.as_ref().is_some_and(|p| p.plan_id == id);
        let existe = self.aprobados.remove(&id).is_some() || pendiente;
        if !existe {
            return false;
        }
        if pendiente {
            self.candidato = None;
        }
        self.ultima_propuesta = None;
        if anunciar {
            salida.push(Evento::PlanInvalidado {
                plan_id: id,
                motivo: "cambió la disponibilidad de la flota".into(),
            });
        }
        true
    }

    pub(crate) fn bloquear(&mut self, unidad: &UnidadId, salida: &mut Vec<Evento>) {
        for id in self.planes_de(unidad) {
            self.invalidar(id, salida, true);
        }
    }

    pub(crate) fn aprobar(&mut self, id: PlanId, ctx: &Contexto) -> Vec<Evento> {
        if !self.candidato.as_ref().is_some_and(|p| p.plan_id == id) {
            return vec![];
        }
        let mut actual = self.candidato.as_ref().cloned();
        if let Some(p) = &mut actual {
            p.plan_id = PlanId(0);
        }
        if actual.as_ref() != Some(&self.calcular(ctx.doctrina)) {
            let mut salida = vec![];
            self.invalidar(id, &mut salida, true);
            self.proponer(ctx, &mut salida);
            return salida;
        }
        let Some(plan) = self.candidato.take() else {
            return vec![];
        };
        let eventos = plan
            .asignaciones
            .iter()
            .map(|a| Evento::UnidadAsignada {
                unidad: a.unidad.clone(),
                incidente: a.incidente.clone(),
                plan_id: Some(id),
                destino: None,
                tipo_ambulancia: a.tipo_ambulancia,
            })
            .collect();
        self.aprobados.insert(id, plan);
        eventos
    }

    pub(crate) fn proponer(&mut self, ctx: &Contexto, salida: &mut Vec<Evento>) {
        if self.incidentes.is_empty() {
            return;
        }
        let plan = self.calcular(ctx.doctrina);
        if self.ultima_propuesta.as_ref() == Some(&plan) || plan.demanda_total == 0 {
            return;
        }
        let Some(numero) = self.secuencia.checked_add(1) else {
            return;
        };
        if let Some(anterior) = self.candidato.take() {
            salida.push(Evento::PlanInvalidado {
                plan_id: anterior.plan_id,
                motivo: "propuesta sustituida".into(),
            });
        }
        self.ultima_propuesta = Some(plan.clone());
        let mut plan = plan;
        plan.plan_id = PlanId(numero);
        self.secuencia = numero;
        self.candidato = Some(plan.clone());
        salida.push(Evento::PlanPropuesto { plan });
    }
}
