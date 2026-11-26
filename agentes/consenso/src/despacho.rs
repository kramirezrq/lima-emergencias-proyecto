//! Máquina de estados que se alimenta SOLO de entradas confirmadas del log.
//! Todas las réplicas aplican lo mismo en el mismo orden.

use crate::log::{Comando, Entrada};
use lima_contratos::{
    Evento, IncidenteId, MapaDeLima, NodoId, PlanId, TipoUnidad, Unidad, UnidadId,
};
use std::collections::{BTreeMap, BTreeSet};

#[derive(Debug, Clone, Default)]
pub struct EstadoDeDespacho {
    pub incidentes: BTreeMap<IncidenteId, NodoId>,
    /// Qué unidades atienden cada incidente.
    pub asignaciones: BTreeMap<IncidenteId, BTreeSet<UnidadId>>,
    pub averiadas: BTreeSet<UnidadId>,
    pub planes_aprobados: BTreeSet<PlanId>,
    pub cruces: BTreeSet<(UnidadId, IncidenteId)>,
}

impl EstadoDeDespacho {
    /// Aplica una entrada confirmada del log de Raft.
    pub fn aplicar(&mut self, entrada: &Entrada) -> Option<Evento> {
        match &entrada.comando {
            Comando::Nada => None,

            Comando::RegistrarIncidente {
                incidente, nodo, ..
            } => {
                self.incidentes.insert(incidente.clone(), *nodo);
                None
            }

            Comando::Asignar { incidente, unidad } => {
                self.asignaciones
                    .entry(incidente.clone())
                    .or_default()
                    .insert(unidad.clone());
                None
            }

            Comando::AprobarPlan { plan_id } => {
                self.planes_aprobados.insert(*plan_id);
                None
            }

            Comando::MarcarAveriada { unidad } => {
                self.averiadas.insert(unidad.clone());
                None
            }

            Comando::Reasignar {
                incidente,
                sale,
                entra,
            } => self.reasignar(incidente, sale, entra),

            Comando::AcordarCruce {
                unidad,
                de,
                a,
                incidente,
            } => {
                let nuevo = self.cruces.insert((unidad.clone(), incidente.clone()));

                nuevo.then(|| Evento::CruceAcordado {
                    unidad: unidad.clone(),
                    de: de.clone(),
                    a: a.clone(),
                    incidente: incidente.clone(),
                    termino: entrada.termino,
                })
            }
        }
    }

    /// Evita publicar dos veces una reasignación repetida.
    fn reasignar(
        &mut self,
        incidente: &IncidenteId,
        sale: &UnidadId,
        entra: &UnidadId,
    ) -> Option<Evento> {
        let unidades = self.asignaciones.entry(incidente.clone()).or_default();

        if unidades.contains(entra) {
            return None;
        }

        unidades.remove(sale);
        unidades.insert(entra.clone());

        Some(Evento::UnidadAsignada {
            unidad: entra.clone(),
            incidente: incidente.clone(),
            plan_id: None,
            destino: None,
            tipo_ambulancia: None,
        })
    }

    /// Devuelve los incidentes atendidos por una unidad.
    pub fn incidentes_de(&self, unidad: &UnidadId) -> Vec<IncidenteId> {
        self.asignaciones
            .iter()
            .filter(|(_, us)| us.contains(unidad))
            .map(|(i, _)| i.clone())
            .collect()
    }

    /// Comprueba si una unidad ya está asignada.
    fn ocupada(&self, unidad: &UnidadId) -> bool {
        self.asignaciones.values().any(|us| us.contains(unidad))
    }

    /// Selecciona una unidad libre del mismo tipo
    /// con el menor tiempo de viaje al incidente.
    pub fn reemplazo(
        &self,
        averiada: &UnidadId,
        incidente: &IncidenteId,
        flota: &[Unidad],
        mapa: &MapaDeLima,
    ) -> Option<Unidad> {
        let tipo = tipo_de(averiada, flota)?;
        let destino = *self.incidentes.get(incidente)?;

        flota
            .iter()
            .filter(|u| u.tipo == tipo && !self.averiadas.contains(&u.id) && !self.ocupada(&u.id))
            .filter_map(|u| {
                crate::tiempos::tiempo_s(mapa, u.nodo, destino).map(|segundos| (u, segundos))
            })
            .min_by(|(a, ta), (b, tb)| ta.total_cmp(tb).then_with(|| a.id.cmp(&b.id)))
            .map(|(u, _)| u.clone())
    }
}

/// Obtiene el tipo de unidad desde la flota o su identificador.
pub fn tipo_de(unidad: &UnidadId, flota: &[Unidad]) -> Option<TipoUnidad> {
    if let Some(u) = flota.iter().find(|u| &u.id == unidad) {
        return Some(u.tipo);
    }

    let prefijo = unidad.0.split('-').next()?.to_uppercase();

    match prefijo.as_str() {
        "AMB" | "SAMU" => Some(TipoUnidad::Ambulancia),
        "BOM" => Some(TipoUnidad::Bomberos),
        "POL" | "PNP" => Some(TipoUnidad::Policia),
        "SER" => Some(TipoUnidad::Serenazgo),
        _ => None,
    }
}
