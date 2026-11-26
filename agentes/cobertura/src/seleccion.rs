use crate::candidatos::Candidato;
use lima_contratos::{Patrulla, UnidadId, ZonaId};
use std::collections::BTreeSet;

/// Propuesta: cobertura evaluada si las patrullas ocupan los puntos elegidos.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct PlanCobertura {
    pub patrullas: Vec<Patrulla>,
    pub cubiertas: Vec<ZonaId>,
    pub sin_cubrir: Vec<ZonaId>,
}

pub(crate) fn greedy(candidatos: &[Candidato], universo: BTreeSet<u32>) -> PlanCobertura {
    let mut pendientes = universo.clone();
    let mut usadas = BTreeSet::new();
    let mut patrullas = Vec::new();
    while let Some((elegido, unidad)) = elegir(candidatos, &pendientes, &usadas) {
        usadas.insert(unidad.clone());
        pendientes.retain(|id| !elegido.zonas.contains(id));
        patrullas.push(Patrulla { unidad, nodo: elegido.nodo });
    }
    patrullas.sort_by(|a, b| a.nodo.0.cmp(&b.nodo.0).then_with(|| a.unidad.cmp(&b.unidad)));
    PlanCobertura {
        patrullas,
        cubiertas: universo.difference(&pendientes).copied().map(ZonaId).collect(),
        sin_cubrir: pendientes.into_iter().map(ZonaId).collect(),
    }
}

fn elegir<'a>(
    candidatos: &'a [Candidato],
    pendientes: &BTreeSet<u32>,
    usadas: &BTreeSet<UnidadId>,
) -> Option<(&'a Candidato, UnidadId)> {
    let mut mejor = None;
    let mut ganancia_max = 0;
    for candidato in candidatos {
        let ganancia = candidato.zonas.intersection(pendientes).count();
        if ganancia <= ganancia_max {
            continue;
        }
        let unidad = candidato
            .accesos
            .iter()
            .filter(|(id, _)| !usadas.contains(*id))
            .min_by(|a, b| a.1.total_cmp(b.1).then_with(|| a.0.cmp(b.0)))
            .map(|(id, _)| id.clone());
        if let Some(unidad) = unidad {
            ganancia_max = ganancia;
            mejor = Some((candidato, unidad));
        }
    }
    mejor
}
