use crate::ErrorDeCobertura;
use lima_contratos::{MapaDeLima, NodoId};
use std::collections::BTreeSet;

/// Frontera suministrada por el llamador, nunca inferida de las zonas.
#[derive(Debug, Clone)]
pub struct Sector {
    pub(crate) distrito: String,
    pub(crate) nodos: BTreeSet<u32>,
}

impl Sector {
    pub fn nuevo(
        distrito: impl Into<String>,
        nodos: impl IntoIterator<Item = NodoId>,
    ) -> Result<Self, ErrorDeCobertura> {
        let distrito = distrito.into();
        let nodos: BTreeSet<_> = nodos.into_iter().map(|n| n.0).collect();
        if distrito.trim().is_empty() || nodos.is_empty() {
            return Err(ErrorDeCobertura::SectorInvalido(distrito));
        }
        Ok(Self { distrito, nodos })
    }

    pub fn distrito(&self) -> &str {
        &self.distrito
    }
    pub fn contiene(&self, nodo: NodoId) -> bool {
        self.nodos.contains(&nodo.0)
    }
}

pub(crate) fn validar_sectores(mapa: &MapaDeLima, sectores: &[Sector]) -> Result<(), ErrorDeCobertura> {
    mapa.validar().map_err(|e| ErrorDeCobertura::MapaInvalido(e.to_string()))?;
    if sectores.is_empty() {
        return Err(ErrorDeCobertura::SinSectores);
    }
    let conocidos: BTreeSet<_> = mapa.nodos.iter().map(|n| n.id.0).collect();
    let mut distritos = BTreeSet::new();
    for sector in sectores {
        if !distritos.insert(&sector.distrito) {
            return Err(ErrorDeCobertura::SectorInvalido(sector.distrito.clone()));
        }
        if let Some(nodo) = sector.nodos.iter().find(|n| !conocidos.contains(n)) {
            return Err(ErrorDeCobertura::NodoInexistente(*nodo));
        }
    }
    Ok(())
}
