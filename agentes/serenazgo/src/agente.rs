use crate::{recorrido::Recorrido, RutasDelDistrito, Territorio};
use lima_contratos::{
    puertos::PlanificadorDeRuta, Agente, AgenteId, Contexto, Evento, Incidente, IncidenteId, MapaDeLima,
    Mensaje, NodoId, Ruta, TipoUnidad, Unidad, UnidadId,
};
use std::collections::{BTreeMap, BTreeSet};

/// Sin flota/territorio configurados no inventa patrullas ni fronteras.
#[derive(Debug, Clone, Default)]
pub struct Serenazgo {
    pub(crate) cruces: crate::cruces::Cruces,
    pub(crate) rutas: RutasDelDistrito,
    pub(crate) aviso: Option<crate::AvisoOrden>,
    pub(crate) flota: BTreeMap<UnidadId, Unidad>,
    pub(crate) incidentes: BTreeMap<IncidenteId, Incidente>,
    pub(crate) finalizadas: BTreeSet<IncidenteId>,
    pub(crate) atendidas: BTreeSet<(UnidadId, IncidenteId)>,
    pub(crate) reservas: BTreeMap<UnidadId, IncidenteId>,
    pub(crate) autorizadas: BTreeSet<UnidadId>,
    pub(crate) notificados: BTreeSet<IncidenteId>,
    pub(crate) avisadas: BTreeSet<(UnidadId, IncidenteId)>,
    pub(crate) recorridos: BTreeMap<UnidadId, Recorrido>,
    ultima_posicion_s: BTreeMap<UnidadId, f64>,
}

impl Serenazgo {
    pub fn con_flota(territorio: Territorio, unidades: Vec<Unidad>) -> Self {
        let flota = unidades
            .into_iter()
            .filter(|u| {
                u.tipo == TipoUnidad::Serenazgo
                    && u.distrito == territorio.distrito()
                    && territorio.contiene(u.nodo)
            })
            .map(|u| (u.id.clone(), u))
            .collect();
        Self { rutas: RutasDelDistrito::nuevo(territorio), flota, ..Self::default() }
    }

    pub fn ocupada(&self, unidad: &UnidadId) -> bool {
        self.reservas.contains_key(unidad)
    }

    pub(crate) fn posiciones(&mut self, ctx: &Contexto) -> Vec<Evento> {
        let mut salida = Vec::new();
        for (id, recorrido) in &mut self.recorridos {
            let Some(posicion) = recorrido.avanzar(ctx.ahora_s) else {
                continue;
            };
            self.ultima_posicion_s.insert(id.clone(), ctx.ahora_s);
            if let Some(unidad) = self.flota.get_mut(id) {
                unidad.nodo = posicion.nodo;
            }
            salida.push(Evento::UnidadEn {
                unidad: id.clone(),
                nodo: posicion.nodo,
                restante_m: posicion.restante_m,
            });
        }
        // Reportar también detenida o libre después de un servicio; no altera la reserva.
        for (id, unidad) in &self.flota {
            let detenida = self.recorridos.get(id).map_or(!self.autorizadas.contains(id), Recorrido::terminado);
            let vencido = self.ultima_posicion_s.get(id).is_some_and(|t|
                ctx.ahora_s - t >= ctx.doctrina.enlace.silencio_max_s / 2.0);
            if detenida && vencido {
                self.ultima_posicion_s.insert(id.clone(), ctx.ahora_s);
                salida.push(Evento::UnidadEn { unidad: id.clone(), nodo: unidad.nodo, restante_m: 0.0 });
            }
        }
        salida
    }
}

impl PlanificadorDeRuta for Serenazgo {
    fn ruta(&self, mapa: &MapaDeLima, de: NodoId, a: NodoId) -> Option<Ruta> {
        self.rutas.ruta(mapa, de, a)
    }
}

impl Agente for Serenazgo {
    fn id(&self) -> AgenteId {
        AgenteId::nuevo("serenazgo")
    }

    fn escucha(&self, evento: &Evento) -> bool {
        matches!(
            evento,
            Evento::UnidadAsignada { .. }
                | Evento::IncidenteReportado { .. }
                | Evento::CalleCerrada { .. }
                | Evento::CalleReabierta { .. }
                | Evento::CruceAcordado { .. }
        )
    }

    fn manejar(&mut self, entrada: &Mensaje, ctx: &Contexto) -> Vec<Evento> {
        match &entrada.evento {
            Evento::IncidenteReportado { incidente } => self.reportada(incidente, ctx),
            Evento::UnidadAsignada { unidad, incidente, .. } => self.asignar(unidad, incidente, true, ctx),
            Evento::CalleCerrada { arista, .. } => {
                self.rutas.cambiar_calle(*arista, false);
                self.reencaminar(ctx)
            }
            Evento::CalleReabierta { arista } => {
                self.rutas.cambiar_calle(*arista, true);
                self.reencaminar(ctx)
            }
            Evento::CruceAcordado { unidad, de, a, incidente, termino } => {
                self.acordar_cruce(&entrada.origen, unidad, de, a, incidente, *termino, ctx)
            }
            _ => Vec::new(),
        }
    }

    fn al_tick(&mut self, ctx: &Contexto) -> Vec<Evento> {
        self.posiciones(ctx)
    }
}
