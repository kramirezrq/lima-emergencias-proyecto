use crate::PlanCobertura;
use lima_contratos::{mapa::Zona, Patrulla, TipoUnidad, Unidad};
use std::collections::BTreeSet;

pub(crate) fn plan_actual(unidades: &[Unidad], zonas: &[Zona], tmax_s: f64) -> PlanCobertura {
    if !tmax_s.is_finite() || tmax_s < 0.0 {
        return PlanCobertura::default();
    }
    let nodos: BTreeSet<_> = zonas.iter().map(|z| z.nodo.0).collect();
    let mut patrullas: Vec<_> = unidades
        .iter()
        .filter(|u| u.tipo == TipoUnidad::Serenazgo && nodos.contains(&u.nodo.0))
        .map(|u| Patrulla { unidad: u.id.clone(), nodo: u.nodo })
        .collect();
    patrullas.sort_by(|a, b| a.unidad.cmp(&b.unidad));
    patrullas.dedup_by(|a, b| a.unidad == b.unidad);
    let puntos: BTreeSet<_> = patrullas.iter().map(|p| p.nodo.0).collect();
    let (cubiertas, sin_cubrir) = zonas.iter().partition::<Vec<_>, _>(|z| puntos.contains(&z.nodo.0));
    PlanCobertura {
        patrullas,
        cubiertas: cubiertas.into_iter().map(|z| z.id).collect(),
        sin_cubrir: sin_cubrir.into_iter().map(|z| z.id).collect(),
    }
}
