//! Correspondencia explícita de vías del proyecto; el modelo no inventa coordenadas.
use crate::ErrorAdmision;
use lima_contratos::{MapaDeLima, NodoId};
use std::collections::{BTreeMap, BTreeSet};

#[derive(Debug, Clone)]
pub struct DireccionConocida {
    pub via: String,
    pub distrito: String,
    pub nodo: NodoId,
}

/// Catálogo confirmado por el operador. No infiere límites distritales por proximidad.
#[derive(Debug, Clone, Default)]
pub struct CatalogoVias {
    entradas: BTreeMap<(String, String), BTreeSet<NodoId>>,
}

fn normalizar(texto: &str) -> String {
    texto
        .to_lowercase()
        .chars()
        .map(|c| match c {
            'á' => 'a',
            'é' => 'e',
            'í' => 'i',
            'ó' => 'o',
            'ú' | 'ü' => 'u',
            c if c.is_alphanumeric() => c,
            _ => ' ',
        })
        .collect::<String>()
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
}

impl CatalogoVias {
    pub fn nuevo(mapa: &MapaDeLima, direcciones: Vec<DireccionConocida>) -> Result<Self, ErrorAdmision> {
        if direcciones.len() > 10000 {
            return Err(ErrorAdmision::Catalogo);
        }
        let mut entradas: BTreeMap<_, BTreeSet<_>> = BTreeMap::new();
        for d in direcciones {
            let (via, distrito) = (normalizar(&d.via), normalizar(&d.distrito));
            if via.is_empty()
                || distrito.is_empty()
                || mapa.nodos.iter().filter(|n| n.id == d.nodo).count() != 1
                || !mapa.zonas.iter().any(|z| normalizar(&z.distrito) == distrito)
            {
                return Err(ErrorAdmision::Catalogo);
            }
            entradas.entry((via, distrito)).or_default().insert(d.nodo);
        }
        Ok(Self { entradas })
    }
    /// Sólo puntos que el mapa nombra y etiqueta con distrito en ese mismo nodo.
    /// Un mapa sin nombres necesita un catálogo externo confirmado, no un nodo del LLM.
    pub fn desde_mapa(mapa: &MapaDeLima) -> Result<Self, ErrorAdmision> {
        let mut direcciones = Vec::new();
        for z in &mapa.zonas {
            if let Some(n) = mapa.nodos.iter().find(|n| n.id == z.nodo && !n.nombre.trim().is_empty()) {
                direcciones.push(DireccionConocida {
                    via: n.nombre.clone(),
                    distrito: z.distrito.clone(),
                    nodo: n.id,
                });
            }
        }
        Self::nuevo(mapa, direcciones)
    }
    pub fn resolver(
        &self,
        via: &str,
        distrito: &str,
        sugerido: Option<NodoId>,
        mapa: &MapaDeLima,
    ) -> Result<NodoId, ErrorAdmision> {
        if via.len() > 512 || distrito.len() > 128 {
            return Err(ErrorAdmision::Ubicacion);
        }
        let posibles =
            self.entradas.get(&(normalizar(via), normalizar(distrito))).ok_or(ErrorAdmision::Ubicacion)?;
        if posibles.len() != 1 {
            return Err(ErrorAdmision::UbicacionAmbigua);
        }
        let nodo = *posibles.first().ok_or(ErrorAdmision::Ubicacion)?;
        if sugerido.is_some_and(|n| n != nodo) || mapa.nodos.iter().filter(|n| n.id == nodo).count() != 1 {
            return Err(ErrorAdmision::Ubicacion);
        }
        Ok(nodo)
    }
}
