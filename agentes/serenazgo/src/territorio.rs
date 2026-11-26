use crate::ErrorDeSerenazgo;
use lima_contratos::{MapaDeLima, NodoId};
use std::collections::BTreeSet;

/// Los nodos sin etiqueta no se consideran autorizados por omisión.
#[derive(Debug, Clone, Default)]
pub struct Territorio {
    distrito: String,
    nodos: BTreeSet<u32>,
}

impl Territorio {
    pub fn nuevo(
        distrito: impl Into<String>,
        nodos: impl IntoIterator<Item = NodoId>,
    ) -> Result<Self, ErrorDeSerenazgo> {
        let distrito = distrito.into();
        let nodos: BTreeSet<_> = nodos.into_iter().map(|n| n.0).collect();
        if distrito.trim().is_empty() || nodos.is_empty() {
            return Err(ErrorDeSerenazgo::TerritorioVacio);
        }
        Ok(Self { distrito, nodos })
    }

    pub fn distrito(&self) -> &str {
        &self.distrito
    }

    pub fn contiene(&self, nodo: NodoId) -> bool {
        self.nodos.contains(&nodo.0)
    }

    pub(crate) fn ampliado(&self, vecino: &Territorio) -> Self {
        Self { distrito: self.distrito.clone(), nodos: self.nodos.union(&vecino.nodos).copied().collect() }
    }

    pub(crate) fn superpone(&self, otro: &Territorio) -> bool {
        !self.nodos.is_disjoint(&otro.nodos)
    }

    pub(crate) fn validar(&self, mapa: &MapaDeLima) -> Result<(), ErrorDeSerenazgo> {
        if self.distrito.is_empty() || self.nodos.is_empty() {
            return Err(ErrorDeSerenazgo::TerritorioVacio);
        }
        let existentes: BTreeSet<_> = mapa.nodos.iter().map(|n| n.id.0).collect();
        match self.nodos.iter().find(|id| !existentes.contains(id)) {
            Some(id) => Err(ErrorDeSerenazgo::NodoInexistente(*id)),
            None => Ok(()),
        }
    }
}
