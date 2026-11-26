//! E3 · Policía. Ver docs/agentes/E3-policia.md
//!
//! Las patrullas reciben su asignación, calculan la ruta con A* propio sin usar calles cerradas,
//! se desvían cuando Infraestructura publica un cierre y reportan su posición en cada tick.
use lima_contratos::puertos::PlanificadorDeRuta;
use lima_contratos::{Agente, AgenteId, AristaId, Contexto, Evento, IncidenteId, MapaDeLima, Mensaje};
use lima_contratos::{NodoId, Ruta, TipoUnidad, Unidad, UnidadId};
use std::collections::{BTreeMap, HashMap};

mod astar;
mod calles;
mod desvio;
mod error;
mod novedades;
mod patrulla;
mod replica;
mod replica_aplicar;
mod transito;
mod viaje;

pub use astar::{buscar, ruta_minima, Paso, Recorrido};
pub use calles::{distancia_m, GrafoDeCalles, Tramo};
pub use error::{ErrorDeRuta, ErrorDeTransito};
pub use patrulla::{Mision, Patrulla};
pub use replica::{
    AveriaReplicada, ErrorReplicaPolicial, EstadoPatrullaReplicado, PosicionReplicada, ReplicaPolicial,
};
pub use transito::Transito;
pub use viaje::{Posicion, Viaje};

#[derive(Default)]
pub struct Policia {
    patrullas: BTreeMap<UnidadId, Patrulla>,
    /// Dónde ocurrió cada incidente reportado: el destino de la patrulla que se le asigne.
    incidentes: HashMap<IncidenteId, NodoId>,
    /// Asignaciones que llegaron antes que su `IncidenteReportado`: se cumplen cuando llegue.
    en_espera: HashMap<IncidenteId, Vec<UnidadId>>,
    transito: Transito,
    /// Instante del último `CalleCerrada` o `CalleReabierta` aplicado a cada calle.
    ultimo_cambio: HashMap<AristaId, f64>,
    /// Se arma con el mapa del contexto la primera vez que hace falta.
    grafo: Option<GrafoDeCalles>,
}

impl Policia {
    /// Toma del escenario solo las unidades de tipo policía.
    pub fn con_patrullas(unidades: &[Unidad]) -> Self {
        let propias = unidades.iter().filter(|u| u.tipo == TipoUnidad::Policia);
        let patrullas = propias.map(|u| (u.id.clone(), Patrulla::nueva(u.id.clone(), u.nodo))).collect();
        Self { patrullas, ..Self::default() }
    }

    /// Falla inyectada por el banco de pruebas: la patrulla se avería en `en_s` y lo publica.
    pub fn con_averia(mut self, unidad: &str, en_s: f64, causa: &str) -> Self {
        if let Some(patrulla) = self.patrullas.get_mut(&UnidadId::nuevo(unidad)) {
            patrulla.programar_averia(en_s, causa);
        }
        self
    }

    pub fn patrulla(&self, unidad: &str) -> Option<&Patrulla> {
        self.patrullas.get(&UnidadId::nuevo(unidad))
    }

    pub fn transito(&self) -> &Transito {
        &self.transito
    }

    /// Patrullas con misión cuyo destino hoy no tiene camino abierto, con su incidente. Es el dato
    /// que un evento de «destino inalcanzable» publicaría si existiera (ver SOLICITUDES, A3).
    pub fn sin_acceso(&self) -> Vec<(UnidadId, IncidenteId)> {
        let con_mision = |(u, p): (&UnidadId, &Patrulla)| Some((u.clone(), p.mision()?.incidente.clone()));
        self.patrullas.iter().filter(|(_, p)| p.sin_acceso()).filter_map(con_mision).collect()
    }

    /// Recargo de peso de una calle (tráfico o inundación) y nueva ruta para quien esté en misión.
    /// Queda listo para el evento de cambio de peso que aún no existe en los contratos.
    pub fn ajustar_peso(
        &mut self,
        arista: AristaId,
        factor: f64,
        ctx: &Contexto,
    ) -> Result<(), ErrorDeTransito> {
        self.transito.ajustar(arista, factor)?;
        tracing::info!(arista = arista.0, factor, "peso de calle actualizado: se recalculan las rutas");
        let grafo = self.grafo.get_or_insert_with(|| GrafoDeCalles::desde_mapa(ctx.mapa));
        self.patrullas.values_mut().for_each(|p| p.planificar(ctx.ahora_s, grafo, &self.transito));
        Ok(())
    }

    fn asignar(&mut self, unidad: &UnidadId, incidente: &IncidenteId, ctx: &Contexto) {
        let Some(patrulla) = self.patrullas.get_mut(unidad) else { return }; // la unidad es de otro agente
        self.en_espera.values_mut().for_each(|unidades| unidades.retain(|u| u != unidad));
        let Some(&destino) = self.incidentes.get(incidente) else {
            tracing::warn!(t = ctx.ahora_s, %unidad, %incidente, "asignación antes del incidente: espera su reporte");
            self.en_espera.entry(incidente.clone()).or_default().push(unidad.clone());
            return;
        };
        let grafo = self.grafo.get_or_insert_with(|| GrafoDeCalles::desde_mapa(ctx.mapa));
        patrulla.asignar(
            Mision { incidente: incidente.clone(), destino },
            ctx.ahora_s,
            grafo,
            &self.transito,
        );
    }

    fn reportar_incidente(&mut self, incidente: &lima_contratos::Incidente, ctx: &Contexto) {
        let pide_patrulla = ctx.doctrina.demanda_para(incidente).contains_key(&TipoUnidad::Policia);
        let (id, nodo, tipo) = (&incidente.id, incidente.nodo.0, incidente.tipo);
        tracing::info!(t = ctx.ahora_s, incidente = %id, ?tipo, nodo, pide_patrulla, "recibe IncidenteReportado");
        self.incidentes.insert(incidente.id.clone(), incidente.nodo);
        for unidad in self.en_espera.remove(&incidente.id).unwrap_or_default() {
            self.asignar(&unidad, &incidente.id, ctx);
        }
    }

    fn al_cambiar_calles(&mut self, ctx: &Contexto) {
        let grafo = self.grafo.get_or_insert_with(|| GrafoDeCalles::desde_mapa(ctx.mapa));
        self.patrullas.values_mut().for_each(|p| p.al_cambiar_calles(ctx.ahora_s, grafo, &self.transito));
    }
}

impl Agente for Policia {
    fn id(&self) -> AgenteId {
        AgenteId::nuevo("policia")
    }

    fn escucha(&self, evento: &Evento) -> bool {
        matches!(
            evento,
            Evento::IncidenteReportado { .. }
                | Evento::UnidadAsignada { .. }
                | Evento::CalleCerrada { .. }
                | Evento::CalleReabierta { .. }
        )
    }

    fn manejar(&mut self, entrada: &Mensaje, ctx: &Contexto) -> Vec<Evento> {
        match &entrada.evento {
            Evento::IncidenteReportado { incidente } => self.reportar_incidente(incidente, ctx),
            Evento::UnidadAsignada { unidad, incidente, .. } => self.asignar(unidad, incidente, ctx),
            Evento::CalleCerrada { .. } | Evento::CalleReabierta { .. } => {
                self.novedad_de_calle(entrada, ctx)
            }
            _ => {}
        }
        Vec::new()
    }

    /// Cada patrulla reporta su posición en cada tick, esté o no en misión.
    fn al_tick(&mut self, ctx: &Contexto) -> Vec<Evento> {
        self.patrullas.values_mut().flat_map(|p| p.al_tick(ctx.ahora_s)).collect()
    }
}

/// Puerto del núcleo: la ruta que tomaría una patrulla con las calles como están ahora.
impl PlanificadorDeRuta for Policia {
    fn ruta(&self, mapa: &MapaDeLima, de: NodoId, a: NodoId) -> Option<Ruta> {
        let Some(grafo) = self.grafo.as_ref() else { return self.transito.ruta(mapa, de, a) };
        ruta_minima(grafo, |t| self.transito.costo_policial(t), de, a).ok().map(|r| r.ruta)
    }
}

#[cfg(test)]
mod pruebas {
    use super::*;

    fn evento(json: &str) -> Evento {
        serde_json::from_str(json).expect("evento de ejemplo válido")
    }

    #[test]
    fn escucha_lo_que_dice_su_documento() {
        let agente = Policia::default();
        for json in [
            r#"{"ev":"IncidenteReportado","id":"INC-1","tipo":"robo","nodo":1,"distrito":"Surco","gravedad":3,"nivel_emergencia":1}"#,
            r#"{"ev":"UnidadAsignada","unidad":"U-1","incidente":"INC-1"}"#,
            r#"{"ev":"CalleCerrada","arista":1,"motivo":"x","emisor":"MML","latencia_s":1.0,"confiabilidad":0.9}"#,
            r#"{"ev":"CalleReabierta","arista":1}"#,
        ] {
            assert!(agente.escucha(&evento(json)), "debe escuchar {json}");
        }
        assert!(!agente.escucha(&evento(r#"{"ev":"LlamadaDescartada","motivo":"falsa"}"#)));
    }
}
