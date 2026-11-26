use crate::{
    astar,
    grafo::{GrafoDistrital, Tramo},
    ErrorDeSerenazgo, Territorio,
};
use lima_contratos::{puertos::PlanificadorDeRuta, AristaId, MapaDeLima, NodoId, Ruta};
use std::collections::BTreeMap;

#[derive(Debug, Clone, Default)]
pub struct RutasDelDistrito {
    territorio: Territorio,
    cambios: BTreeMap<u32, bool>,
}

impl RutasDelDistrito {
    pub fn nuevo(territorio: Territorio) -> Self {
        Self { territorio, cambios: BTreeMap::new() }
    }
    pub fn territorio(&self) -> &Territorio {
        &self.territorio
    }
    pub(crate) fn en_territorio(&self, territorio: Territorio) -> Self {
        Self { territorio, cambios: self.cambios.clone() }
    }
    pub fn cambiar_calle(&mut self, arista: AristaId, abierta: bool) {
        self.cambios.insert(arista.0, abierta);
    }

    pub fn buscar(&self, mapa: &MapaDeLima, de: NodoId, a: NodoId) -> Result<Option<Ruta>, ErrorDeSerenazgo> {
        self.detallada(mapa, de, a).map(|r| r.map(|(ruta, _)| ruta))
    }

    pub(crate) fn detallada(
        &self,
        mapa: &MapaDeLima,
        de: NodoId,
        a: NodoId,
    ) -> Result<Option<(Ruta, Vec<Tramo>)>, ErrorDeSerenazgo> {
        for nodo in [de, a] {
            if !mapa.nodos.iter().any(|n| n.id == nodo) {
                return Err(ErrorDeSerenazgo::NodoInexistente(nodo.0));
            }
            if !self.territorio.contiene(nodo) {
                return Err(ErrorDeSerenazgo::NodoNoAutorizado(nodo.0));
            }
        }
        let grafo = GrafoDistrital::construir(mapa, &self.territorio, &self.cambios)?;
        astar::buscar(&grafo, de, a)
    }
}

impl PlanificadorDeRuta for RutasDelDistrito {
    fn ruta(&self, mapa: &MapaDeLima, de: NodoId, a: NodoId) -> Option<Ruta> {
        self.buscar(mapa, de, a).ok().flatten()
    }
}
