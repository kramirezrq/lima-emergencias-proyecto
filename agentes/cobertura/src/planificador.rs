use crate::{
    candidatos, sector::validar_sectores, seleccion::greedy, ErrorDeCobertura, PlanCobertura, Sector,
};
use lima_contratos::{mapa::Zona, AristaId, MapaDeLima, Unidad};
use std::collections::{BTreeMap, BTreeSet};

#[derive(Debug, Clone)]
pub struct PlanificadorCobertura {
    mapa: MapaDeLima,
    sectores: Vec<Sector>,
    cambios: BTreeMap<u32, bool>,
}

impl PlanificadorCobertura {
    pub fn nuevo(mapa: MapaDeLima, sectores: Vec<Sector>) -> Result<Self, ErrorDeCobertura> {
        validar_sectores(&mapa, &sectores)?;
        Ok(Self { mapa, sectores, cambios: BTreeMap::new() })
    }

    pub fn cambiar_calle(&mut self, arista: AristaId, abierta: bool) {
        self.cambios.insert(arista.0, abierta);
    }

    pub fn planificar(
        &self,
        zonas: &[Zona],
        unidades: &[Unidad],
        tmax_s: f64,
    ) -> Result<PlanCobertura, ErrorDeCobertura> {
        self.en_mapa(&self.mapa, zonas, unidades, tmax_s)
    }

    pub fn en_mapa(
        &self,
        mapa: &MapaDeLima,
        zonas: &[Zona],
        unidades: &[Unidad],
        tmax_s: f64,
    ) -> Result<PlanCobertura, ErrorDeCobertura> {
        validar_sectores(mapa, &self.sectores)?;
        validar_entrada(mapa, zonas, unidades, tmax_s)?;
        let candidatos = candidatos::construir(mapa, &self.sectores, zonas, unidades, tmax_s, &self.cambios)?;
        let universo = zonas.iter().map(|z| z.id.0).collect();
        let plan = greedy(&candidatos, universo);
        if !plan.sin_cubrir.is_empty() {
            let universo = zonas.iter().map(|z| z.id.0).collect();
            if let Some(completo) = crate::rescate::rescatar(&candidatos, &universo) {
                return Ok(completo);
            }
        }
        Ok(plan)
    }
}

fn validar_entrada(
    mapa: &MapaDeLima,
    zonas: &[Zona],
    unidades: &[Unidad],
    tmax_s: f64,
) -> Result<(), ErrorDeCobertura> {
    if !tmax_s.is_finite() || tmax_s < 0.0 {
        return Err(ErrorDeCobertura::TiempoInvalido);
    }
    let mut ids = BTreeSet::new();
    for zona in zonas {
        if !ids.insert(zona.id.0) || !mapa.zonas.iter().any(|z| z == zona) {
            return Err(ErrorDeCobertura::ZonaInvalida(zona.id.0));
        }
    }
    let mut ids = BTreeSet::new();
    for unidad in unidades {
        if !ids.insert(&unidad.id) {
            return Err(ErrorDeCobertura::UnidadRepetida(unidad.id.0.clone()));
        }
    }
    Ok(())
}
