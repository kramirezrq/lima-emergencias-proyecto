use crate::{red_vial::RedVial, ErrorDeCobertura, Sector};
use lima_contratos::{mapa::Zona, MapaDeLima, NodoId, TipoUnidad, Unidad, UnidadId};
use std::collections::{BTreeMap, BTreeSet};

pub(crate) struct Candidato {
    pub nodo: NodoId,
    pub distrito: String,
    pub zonas: BTreeSet<u32>,
    pub accesos: BTreeMap<UnidadId, f64>,
}

pub(crate) fn construir(
    mapa: &MapaDeLima,
    sectores: &[Sector],
    zonas: &[Zona],
    unidades: &[Unidad],
    tmax_s: f64,
    cambios: &BTreeMap<u32, bool>,
) -> Result<Vec<Candidato>, ErrorDeCobertura> {
    let mut salida = Vec::new();
    for sector in sectores {
        let red = RedVial::construir(mapa, sector, cambios)?;
        let zonas: Vec<_> = zonas
            .iter()
            .filter(|z| z.distrito == sector.distrito && sector.contiene(z.nodo))
            .map(|z| (z.id.0, red.costos(z.nodo)))
            .collect();
        let accesos: Vec<_> = unidades
            .iter()
            .filter(|u| {
                u.tipo == TipoUnidad::Serenazgo && u.distrito == sector.distrito && sector.contiene(u.nodo)
            })
            .map(|u| (u.id.clone(), red.costos(u.nodo)))
            .collect();
        salida.extend(para_sector(sector, &zonas, &accesos, tmax_s));
    }
    salida.sort_by(|a, b| a.nodo.0.cmp(&b.nodo.0).then_with(|| a.distrito.cmp(&b.distrito)));
    Ok(salida)
}

fn para_sector(
    sector: &Sector,
    zonas: &[(u32, BTreeMap<u32, f64>)],
    unidades: &[(UnidadId, BTreeMap<u32, f64>)],
    tmax_s: f64,
) -> Vec<Candidato> {
    let mut salida = Vec::new();
    for nodo in &sector.nodos {
        let zonas: BTreeSet<_> = zonas
            .iter()
            .filter(|(_, distancias)| distancias.get(nodo).is_some_and(|d| *d <= tmax_s))
            .map(|(id, _)| *id)
            .collect();
        let accesos: BTreeMap<_, _> = unidades
            .iter()
            .filter_map(|(id, distancias)| distancias.get(nodo).map(|costo| (id.clone(), *costo)))
            .collect();
        if !zonas.is_empty() && !accesos.is_empty() {
            salida.push(Candidato { nodo: NodoId(*nodo), distrito: sector.distrito.clone(), zonas, accesos });
        }
    }
    salida
}
