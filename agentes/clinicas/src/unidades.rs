//! Lo que E9 sabe de cada unidad: a qué clínica la mandaron y dónde se vio por última vez.
use lima_contratos::{ClinicaId, NodoId, UnidadId};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct SeguimientoDeUnidades {
    destino: BTreeMap<UnidadId, ClinicaId>,
    ultimo_nodo: BTreeMap<UnidadId, NodoId>,
}

impl SeguimientoDeUnidades {
    /// De `UnidadAsignada`: sin `destino` no se borra lo que ya sabíamos.
    pub fn asignada(&mut self, unidad: &UnidadId, destino: Option<&ClinicaId>) {
        if let Some(d) = destino {
            self.destino.insert(unidad.clone(), d.clone());
        }
    }

    /// De `UnidadEn`.
    pub fn vista_en(&mut self, unidad: &UnidadId, nodo: NodoId) {
        self.ultimo_nodo.insert(unidad.clone(), nodo);
    }

    pub fn destino(&self, unidad: &UnidadId) -> Option<&ClinicaId> {
        self.destino.get(unidad)
    }

    pub fn ultimo_nodo(&self, unidad: &UnidadId) -> Option<NodoId> {
        self.ultimo_nodo.get(unidad).copied()
    }
}

#[cfg(test)]
mod pruebas {
    use super::*;

    #[test]
    fn recuerda_destino_y_posicion() {
        let mut s = SeguimientoDeUnidades::default();
        let u = UnidadId::nuevo("AMB-01");
        s.asignada(&u, Some(&ClinicaId::nuevo("CLI-03")));
        s.asignada(&u, None);
        s.vista_en(&u, NodoId(7));
        assert_eq!(s.destino(&u), Some(&ClinicaId::nuevo("CLI-03")));
        assert_eq!(s.ultimo_nodo(&u), Some(NodoId(7)));
        assert_eq!(s.ultimo_nodo(&UnidadId::nuevo("AMB-02")), None);
    }
}
