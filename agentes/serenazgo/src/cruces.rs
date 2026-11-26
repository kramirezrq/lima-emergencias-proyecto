use crate::{Serenazgo, Vecino};
use lima_contratos::{doctrina::CruceSerenazgo, Contexto, Evento, Incidente, IncidenteId, UnidadId};
use std::collections::{BTreeMap, BTreeSet};
#[derive(Debug, Clone, Default)]
pub(crate) struct Cruces {
    pub provincia: String,
    pub vecinos: BTreeMap<String, Vecino>,
    pub solicitudes: BTreeSet<(UnidadId, IncidenteId)>,
    pub acuerdos: BTreeMap<(UnidadId, IncidenteId), u64>,
    pub ordenes: BTreeSet<(UnidadId, IncidenteId)>,
}
/// Supuesto de diseño explícito: nivel 2+ o gravedad 4+ o heridos identifica urgencia.
/// El contrato no contiene un campo booleano de urgencia en Incidente.
fn urgente(i: &Incidente) -> bool {
    i.nivel_emergencia >= 2 || i.gravedad >= 4 || i.heridos > 0
}
impl Serenazgo {
    pub(crate) fn puede_pedir_cruce(&self, i: &Incidente, ctx: &Contexto) -> bool {
        urgente(i)
            && ctx.doctrina.reglas.permitir_cruce_distrito.serenazgo != CruceSerenazgo::Nunca
            && self.rutas_vecino(i, ctx).is_some()
    }
    pub(crate) fn elegir_cruce(&self, i: &Incidente, ctx: &Contexto) -> Option<UnidadId> {
        if !self.puede_pedir_cruce(i, ctx) {
            return None;
        }
        let rutas = self.rutas_vecino(i, ctx)?;
        self.flota
            .values()
            .filter(|u| {
                !self.reservas.contains_key(&u.id)
                    && !self.cruces.solicitudes.iter().any(|(id, _)| id == &u.id)
            })
            .filter_map(|u| {
                rutas.buscar(ctx.mapa, u.nodo, i.nodo).ok().flatten().map(|r| (u.id.clone(), r.costo_s))
            })
            .min_by(|a, b| a.1.total_cmp(&b.1).then_with(|| a.0.cmp(&b.0)))
            .map(|(id, _)| id)
    }
    pub(crate) fn pedir_cruce(
        &mut self,
        u: &UnidadId,
        id: &IncidenteId,
        firme: bool,
        ctx: &Contexto,
    ) -> Vec<Evento> {
        let (Some(unidad), Some(i)) = (self.flota.get(u), self.incidentes.get(id)) else {
            return vec![];
        };
        if self.reserva_incompatible(u, id, firme) || !self.puede_pedir_cruce(i, ctx) {
            return vec![];
        }
        let Some(rutas) = self.rutas_vecino(i, ctx) else {
            return vec![];
        };
        if rutas.buscar(ctx.mapa, unidad.nodo, i.nodo).ok().flatten().is_none() {
            return vec![];
        }
        let clave = (u.clone(), id.clone());
        if firme {
            self.cruces.ordenes.insert(clave.clone());
        }
        if self.cruces.acuerdos.contains_key(&clave) || !self.cruces.solicitudes.insert(clave) {
            return vec![];
        }
        vec![Evento::SolicitudCruce {
            unidad: u.clone(),
            de: self.rutas.territorio().distrito().into(),
            a: i.distrito.clone(),
            incidente: id.clone(),
            urgencia: true,
        }]
    }
}

impl Serenazgo {
    pub(crate) fn esperar_cruce(
        &mut self,
        u: &UnidadId,
        id: &IncidenteId,
        firme: bool,
        ctx: &Contexto,
    ) -> Option<Vec<Evento>> {
        if !self.es_externo(id) {
            return None;
        }
        let salida = self.pedir_cruce(u, id, firme, ctx);
        let clave = (u.clone(), id.clone());
        if self.cruces.acuerdos.contains_key(&clave) {
            return None;
        }
        if firme {
            let causa = if self.cruces.solicitudes.contains(&clave) {
                "cruce pendiente de acuerdo"
            } else {
                "sin cruce autorizado o sin ruta vecina"
            };
            self.avisar_orden(u, id, causa.into(), ctx.ahora_s);
        }
        Some(salida)
    }
}
