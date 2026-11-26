//! Dobles de prueba de agentes de OTROS equipos, solo para correr los escenarios del profesor
//! que los piden. No son los agentes reales: hacen lo mínimo que el contrato promete.
use agente_infraestructura::{exceptuada, RedVial};
use lima_contratos::Ruta;
use lima_contratos::{Agente, AgenteId, Contexto, Evento, IncidenteId, Mensaje, NodoId, TipoUnidad, Unidad, UnidadId};
use petgraph::algo::astar;
use petgraph::visit::EdgeFiltered;
use std::collections::{BTreeMap, BTreeSet, HashMap};

/// Ruta de los dobles de E1 y E2 con el oráculo de petgraph (solo en pruebas): las unidades
/// exceptuadas pasan por calles cerradas.
fn ruta_de(red: &RedVial, tipo: TipoUnidad, de: NodoId, a: NodoId) -> Option<Ruta> {
    let (inicio, meta) = (red.indice_de(de)?, red.indice_de(a)?);
    let grafo = red.grafo();
    let transitables = EdgeFiltered::from_fn(grafo, |e| exceptuada(tipo) || !e.weight().esta_cerrada());
    let (costo_s, camino) = astar(&transitables, inicio, |n| n == meta, |e| e.weight().peso_s(), |_| 0.0)?;
    Some(Ruta { nodos: camino.into_iter().map(|n| grafo[n]).collect(), costo_s })
}

/// Hace de E5 (y del Sí de E8): al reportarse un incidente asigna al instante una unidad libre
/// de cada tipo que pide la doctrina. A la ambulancia le da como destino la clínica más cercana.
pub struct DespachadorDePrueba {
    unidades: Vec<Unidad>,
    ocupadas: BTreeSet<UnidadId>,
}

impl DespachadorDePrueba {
    pub fn nuevo(unidades: &[Unidad]) -> Self {
        Self { unidades: unidades.to_vec(), ocupadas: BTreeSet::new() }
    }
}

impl Agente for DespachadorDePrueba {
    fn id(&self) -> AgenteId {
        AgenteId::nuevo("despachador-de-prueba")
    }

    fn escucha(&self, evento: &Evento) -> bool {
        matches!(evento, Evento::IncidenteReportado { .. })
    }

    fn manejar(&mut self, entrada: &Mensaje, ctx: &Contexto) -> Vec<Evento> {
        let Evento::IncidenteReportado { incidente } = &entrada.evento else { return Vec::new() };
        let red = RedVial::desde_mapa(ctx.mapa);
        let hasta = |c: &&lima_contratos::mapa::Clinica| {
            ruta_de(&red, TipoUnidad::Ambulancia, incidente.nodo, c.nodo).map_or(f64::INFINITY, |r| r.costo_s)
        };
        let clinica = ctx.mapa.clinicas.iter().min_by(|a, b| hasta(a).total_cmp(&hasta(b))).map(|c| c.id.clone());
        let mut eventos = Vec::new();
        for (tipo, cuantas) in ctx.doctrina.demanda_para(incidente) {
            let libres = self.unidades.iter().filter(|u| u.tipo == tipo && !self.ocupadas.contains(&u.id));
            for unidad in libres.take(usize::from(cuantas)).cloned().collect::<Vec<_>>() {
                self.ocupadas.insert(unidad.id.clone());
                eventos.push(Evento::UnidadAsignada {
                    unidad: unidad.id,
                    incidente: incidente.id.clone(),
                    plan_id: None,
                    destino: clinica.clone().filter(|_| tipo == TipoUnidad::Ambulancia),
                    tipo_ambulancia: unidad.tipo_ambulancia,
                });
            }
        }
        eventos
    }
}

/// Hace de E1: va al incidente y luego a la clínica por la ruta que Infraestructura le permite
/// a una ambulancia, es decir, pasando por las calles cerradas.
pub struct AmbulanciaDePrueba {
    posiciones: BTreeMap<UnidadId, NodoId>,
    incidentes: HashMap<IncidenteId, NodoId>,
    /// Unidad -> (nodo de destino, instante de llegada, instante de salida).
    viajes: BTreeMap<UnidadId, (NodoId, f64, f64)>,
    red: Option<RedVial>,
}

impl AmbulanciaDePrueba {
    pub fn nueva(unidades: &[Unidad]) -> Self {
        let propias = unidades.iter().filter(|u| u.tipo == TipoUnidad::Ambulancia);
        let posiciones = propias.map(|u| (u.id.clone(), u.nodo)).collect();
        Self { posiciones, incidentes: HashMap::new(), viajes: BTreeMap::new(), red: None }
    }
}

impl Agente for AmbulanciaDePrueba {
    fn id(&self) -> AgenteId {
        AgenteId::nuevo("ambulancia-de-prueba")
    }

    fn escucha(&self, evento: &Evento) -> bool {
        use Evento::{CalleCerrada, CalleReabierta, IncidenteReportado, UnidadAsignada};
        matches!(
            evento,
            IncidenteReportado { .. } | UnidadAsignada { .. } | CalleCerrada { .. } | CalleReabierta { .. }
        )
    }

    fn manejar(&mut self, entrada: &Mensaje, ctx: &Contexto) -> Vec<Evento> {
        let red = self.red.get_or_insert_with(|| RedVial::desde_mapa(ctx.mapa));
        red.aplicar(&entrada.evento).expect("evento de calles válido");
        match &entrada.evento {
            Evento::IncidenteReportado { incidente } => {
                self.incidentes.insert(incidente.id.clone(), incidente.nodo);
            }
            Evento::UnidadAsignada { unidad, incidente, destino, .. } => {
                let (Some(&origen), Some(&herido)) = (self.posiciones.get(unidad), self.incidentes.get(incidente))
                else {
                    return Vec::new();
                };
                let clinica =
                    ctx.mapa.clinicas.iter().find(|c| Some(&c.id) == destino.as_ref()).map_or(herido, |c| c.nodo);
                let tramo = |de, a| ruta_de(red, TipoUnidad::Ambulancia, de, a).expect("la ambulancia siempre llega");
                let (ida, traslado) = (tramo(origen, herido), tramo(herido, clinica));
                let llegada_s = ctx.ahora_s + ida.costo_s + traslado.costo_s;
                self.viajes.insert(unidad.clone(), (clinica, llegada_s, ctx.ahora_s));
            }
            _ => {}
        }
        Vec::new()
    }

    fn al_tick(&mut self, ctx: &Contexto) -> Vec<Evento> {
        for (unidad, (destino, llegada_s, _)) in &self.viajes {
            if ctx.ahora_s >= *llegada_s {
                self.posiciones.insert(unidad.clone(), *destino);
            }
        }
        // El doble no interpola la posición: en camino reporta un restante nominal (10 m por segundo
        // que falta). Como Policía, reporta la asignación recién desde el tick siguiente.
        let en = |(unidad, nodo): (&UnidadId, &NodoId)| {
            let en_camino = self.viajes.get(unidad).filter(|v| ctx.ahora_s > v.2);
            let falta_s = en_camino.map_or(0.0, |v| (v.1 - ctx.ahora_s).max(0.0));
            Evento::UnidadEn { unidad: unidad.clone(), nodo: *nodo, restante_m: falta_s * 10.0 }
        };
        self.posiciones.iter().map(en).collect()
    }
}
