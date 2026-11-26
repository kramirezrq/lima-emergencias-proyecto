use crate::{Bomberos, ErrorBomberos};
use lima_contratos::{Contexto, Evento, IncidenteId, Mensaje, PlanId};

impl Bomberos {
    pub(crate) fn comprobar_plan(&self, plan: Option<PlanId>) -> Result<(), ErrorBomberos> {
        if let Some(id) = plan {
            if self.central()?.invalidos.contains(&id) {
                return Err(ErrorBomberos::PlanInvalidado(id.0));
            }
        }
        Ok(())
    }
    pub(crate) fn vincular_plan(
        &self,
        incidente: &IncidenteId,
        plan: Option<PlanId>,
    ) -> Result<(), ErrorBomberos> {
        let (Some(unidad), Some(plan)) = (&self.unidad, plan) else {
            return Ok(());
        };
        let mut c = self.central()?;
        if c.unidades.get(unidad).is_some_and(|u| u.disponible && u.incidente.as_ref() == Some(incidente)) {
            c.planes.insert(unidad.clone(), plan);
        }
        Ok(())
    }
    pub(crate) fn gestionar_cancelacion(
        &mut self,
        m: &Mensaje,
        ctx: &Contexto,
    ) -> Result<bool, ErrorBomberos> {
        let Evento::PlanInvalidado { plan_id, .. } = m.evento else {
            return Ok(false);
        };
        // E5 anuncia una invalidación interna ya confirmada. La externa respeta doctrina.
        if m.origen != "despachador" && !ctx.doctrina.reglas.permitir_invalidar_plan_aprobado {
            return Ok(true);
        }
        let detener = {
            let mut c = self.central()?;
            c.invalidos.insert(plan_id);
            let unidades: Vec<_> =
                c.planes.iter().filter(|(_, p)| **p == plan_id).map(|(u, _)| u.clone()).collect();
            for id in unidades {
                if let Some(u) = c.unidades.get_mut(&id) {
                    u.incidente = None;
                }
            }
            let detener = self.unidad.as_ref().is_some_and(|id| c.planes.get(id) == Some(&plan_id));
            if detener {
                if let Some(id) = &self.unidad {
                    c.planes.remove(id);
                }
            }
            detener
        };
        if detener {
            self.viaje = None;
            self.ultima_posicion = None;
        }
        Ok(true)
    }
}
