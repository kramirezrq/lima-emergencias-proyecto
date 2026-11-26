//! A* propio heredado, separado por responsabilidad. Bomberos está exceptuado de cierres.
use crate::{busqueda, grafo_rutas::GrafoBomberos, ErrorBomberos};
use lima_contratos::{puertos::PlanificadorDeRuta, MapaDeLima, NodoId, Ruta};

#[derive(Debug, Default, Clone, Copy)]
pub struct PlanificadorBomberos;
impl PlanificadorBomberos {
    pub fn intentar_ruta(
        &self,
        mapa: &MapaDeLima,
        de: NodoId,
        a: NodoId,
    ) -> Result<Option<Ruta>, ErrorBomberos> {
        busqueda::buscar(&GrafoBomberos::nuevo(mapa)?, de, a)
    }
}
impl PlanificadorDeRuta for PlanificadorBomberos {
    fn ruta(&self, mapa: &MapaDeLima, de: NodoId, a: NodoId) -> Option<Ruta> {
        self.intentar_ruta(mapa, de, a).ok().flatten()
    }
}
