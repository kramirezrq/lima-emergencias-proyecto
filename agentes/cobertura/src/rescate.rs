//! Rescate exacto para la frontera verificable del curso (hasta quince zonas).
//! No convierte una solución greedy parcial en prueba de infactibilidad.
use crate::{candidatos::Candidato, PlanCobertura};
use lima_contratos::{Patrulla, UnidadId, ZonaId};
use std::collections::{BTreeMap, BTreeSet};
type Grupo<'a> = (Vec<UnidadId>, Vec<&'a Candidato>);

pub(crate) fn rescatar(candidatos: &[Candidato], universo: &BTreeSet<u32>) -> Option<PlanCobertura> {
    if universo.len() > 15 {
        return None;
    }
    let mut grupos: BTreeMap<Vec<UnidadId>, Vec<&Candidato>> = BTreeMap::new();
    for c in candidatos {
        grupos.entry(c.accesos.keys().cloned().collect()).or_default().push(c);
    }
    let grupos: Vec<Grupo<'_>> = grupos.into_iter().collect();
    if !independientes(&grupos) {
        return None;
    }
    let mut cubiertas = BTreeSet::new();
    let mut patrullas = Vec::new();
    for (unidades, opciones) in grupos {
        let zonas: BTreeSet<_> = opciones.iter().flat_map(|c| c.zonas.iter().copied()).collect();
        let elegidos = resolver(&opciones, &zonas)?;
        if elegidos.len() > unidades.len() {
            return None;
        }
        patrullas.extend(asignar(&opciones, &elegidos)?);
        cubiertas.extend(zonas);
    }
    if &cubiertas != universo {
        return None;
    }
    patrullas.sort_by(|a, b| a.nodo.0.cmp(&b.nodo.0).then_with(|| a.unidad.cmp(&b.unidad)));
    Some(PlanCobertura {
        patrullas,
        cubiertas: cubiertas.into_iter().map(ZonaId).collect(),
        sin_cubrir: vec![],
    })
}

fn independientes(grupos: &[Grupo<'_>]) -> bool {
    let mut unidades = BTreeSet::new();
    let mut zonas = BTreeSet::new();
    for (ids, candidatos) in grupos {
        if ids.iter().any(|id| !unidades.insert(id)) {
            return false;
        }
        let propias: BTreeSet<_> = candidatos.iter().flat_map(|c| c.zonas.iter()).collect();
        if propias.into_iter().any(|z| !zonas.insert(z)) {
            return false;
        }
    }
    true
}

fn resolver(candidatos: &[&Candidato], zonas: &BTreeSet<u32>) -> Option<Vec<usize>> {
    let indices: BTreeMap<_, _> = zonas.iter().enumerate().map(|(n, z)| (*z, n)).collect();
    let mut unicos = BTreeMap::new();
    for (i, c) in candidatos.iter().enumerate() {
        let mask = c.zonas.iter().fold(0u16, |m, z| m | (1 << indices[z]));
        unicos.entry(mask).or_insert(i);
    }
    let opciones: Vec<_> = unicos.into_iter().collect();
    let total = (1u16 << zonas.len()) - 1;
    let mut memo = vec![None; usize::from(total) + 1];
    buscar(total, &opciones, &mut memo)
}

type Memo = Vec<Option<Option<Vec<usize>>>>;
fn buscar(pendientes: u16, opciones: &[(u16, usize)], memo: &mut Memo) -> Option<Vec<usize>> {
    if pendientes == 0 {
        return Some(vec![]);
    }
    if let Some(resultado) = &memo[usize::from(pendientes)] {
        return resultado.clone();
    }
    let primero = 1 << pendientes.trailing_zeros();
    let mut mejor: Option<Vec<usize>> = None;
    for &(mask, indice) in opciones.iter().filter(|(m, _)| m & primero != 0) {
        if let Some(mut resto) = buscar(pendientes & !mask, opciones, memo) {
            resto.push(indice);
            if mejor.as_ref().is_none_or(|m| resto.len() < m.len()) {
                mejor = Some(resto);
            }
        }
    }
    memo[usize::from(pendientes)] = Some(mejor.clone());
    mejor
}

fn asignar(candidatos: &[&Candidato], elegidos: &[usize]) -> Option<Vec<Patrulla>> {
    let mut usadas = BTreeSet::new();
    let mut patrullas = Vec::new();
    for &i in elegidos {
        let c = candidatos[i];
        let unidad = c
            .accesos
            .iter()
            .filter(|(id, _)| !usadas.contains(*id))
            .min_by(|a, b| a.1.total_cmp(b.1).then_with(|| a.0.cmp(b.0)))?
            .0
            .clone();
        usadas.insert(unidad.clone());
        patrullas.push(Patrulla { unidad, nodo: c.nodo });
    }
    Some(patrullas)
}

#[cfg(test)]
#[path = "rescate_pruebas.rs"]
mod pruebas;
