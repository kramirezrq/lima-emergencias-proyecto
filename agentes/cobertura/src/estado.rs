use crate::{Cobertura, PlanCobertura};
use lima_contratos::{AristaId, Contexto, Evento, IncidenteId, NodoId, UnidadId};
use std::collections::BTreeSet;

impl Cobertura {
    pub fn reservar(&mut self, unidad: &UnidadId, incidente: &IncidenteId) -> bool {
        if !self.unidades.contains_key(unidad)
            || self.ocupadas.contains_key(unidad)
            || self.liberadas.contains(&(unidad.clone(), incidente.clone()))
            || self.descartadas.contains(&(unidad.clone(), incidente.clone()))
        {
            return false;
        }
        self.ocupadas.insert(unidad.clone(), incidente.clone());
        self.sucio = true;
        true
    }

    /// Confirmación explícita por el controlador; un GPS de llegada no libera.
    pub fn liberar(&mut self, unidad: &UnidadId, incidente: &IncidenteId) -> bool {
        if self.ocupadas.get(unidad) != Some(incidente) || self.en_recorrido.contains(unidad) {
            return false;
        }
        self.ocupadas.remove(unidad);
        self.confirmadas.remove(unidad);
        self.liberadas.insert((unidad.clone(), incidente.clone()));
        self.sucio = true;
        true
    }

    pub(crate) fn posicion(
        &mut self,
        unidad: &UnidadId,
        nodo: NodoId,
        restante: f64,
        ctx: &Contexto,
    ) -> bool {
        if !restante.is_finite() || restante < 0.0 || !ctx.mapa.nodos.iter().any(|n| n.id == nodo) {
            return false;
        }
        if !self.unidades.contains_key(unidad) {
            return false;
        }
        if let Some(incidente) = self.pendientes.get(unidad).cloned() {
            let llega = self.incidentes.get(&incidente) == Some(&nodo);
            if restante > 0.0 || llega {
                self.pendientes.remove(unidad);
                self.confirmar_orden(unidad, &incidente);
            }
        }
        let Some(conocida) = self.unidades.get_mut(unidad) else {
            return false;
        };
        conocida.nodo = nodo;
        if restante > 0.0 {
            self.en_recorrido.insert(unidad.clone());
        } else {
            self.en_recorrido.remove(unidad);
        }
        true
    }

    pub(crate) fn calle(&mut self, arista: AristaId, abierta: bool) -> bool {
        let Some(planificador) = &mut self.planificador else {
            return false;
        };
        planificador.cambiar_calle(arista, abierta);
        true
    }

    fn calcular(&self, ctx: &Contexto, tmax_s: f64) -> Result<PlanCobertura, crate::ErrorDeCobertura> {
        let unidades: Vec<_> = self
            .unidades
            .values()
            .filter(|u| {
                !self.ocupadas.contains_key(&u.id)
                    && !self.en_recorrido.contains(&u.id)
                    && !self.pendientes.contains_key(&u.id)
            })
            .cloned()
            .collect();
        match &self.planificador {
            Some(planificador) => planificador.en_mapa(ctx.mapa, &ctx.mapa.zonas, &unidades, tmax_s),
            None => self.evaluar(&ctx.mapa.zonas, &unidades, tmax_s),
        }
    }

    pub(crate) fn publicar(&mut self, ctx: &Contexto) -> Vec<Evento> {
        let umbral = ctx.doctrina.tiempo_max_respuesta_s.get(&self.tipo).copied();
        if self.mapa_anterior.as_ref() != Some(ctx.mapa) || self.umbral_anterior != umbral {
            self.sucio = true;
            self.mapa_anterior = Some(ctx.mapa.clone());
            self.umbral_anterior = umbral;
        }
        if !self.sucio {
            return Vec::new();
        }
        let Some(tmax) = umbral else {
            self.ultimo_error = Some(crate::ErrorDeCobertura::SinUmbral(self.tipo));
            self.ultimo_plan = None;
            return Vec::new();
        };
        self.sucio = false;
        let plan = match self.calcular(ctx, f64::from(tmax)) {
            Ok(plan) => {
                self.ultimo_error = None;
                self.ultimo_plan = Some(plan.clone());
                plan
            }
            Err(error) => {
                self.ultimo_error = Some(error);
                self.ultimo_plan = None;
                PlanCobertura::default()
            }
        };
        let puntos: BTreeSet<_> = plan.patrullas.iter().map(|p| p.nodo.0).collect();
        let evento = Evento::Cobertura {
            puntos: puntos.into_iter().map(NodoId).collect(),
            zonas_cubiertas: plan.cubiertas.len() as u32,
            tmax_s: f64::from(tmax),
        };
        if self.ultima.as_ref() == Some(&evento) {
            return Vec::new();
        }
        self.ultima = Some(evento.clone());
        vec![evento]
    }
}
