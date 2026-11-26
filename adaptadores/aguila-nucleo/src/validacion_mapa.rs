//! Pantalla «Mapa»: validación del mapa y tiempos de ruta de cada zona a cada clínica.

use lima_adaptadores_grafo::GrafoDeLima;
use lima_contratos::MapaDeLima;
use serde::Serialize;

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct RutaZonaClinica {
    pub zona: u32,
    pub distrito: String,
    pub clinica: String,
    pub nombre_clinica: String,
    /// `None` si no hay camino con las calles abiertas.
    pub costo_s: Option<f64>,
    pub nodos: usize,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct ValidacionDelMapa {
    /// `MapaDeLima::validar`: referencias, ids únicos y un solo componente.
    pub valido: bool,
    pub error: Option<String>,
    pub nodos: usize,
    pub aristas: usize,
    pub aristas_cerradas: usize,
    pub rutas: Vec<RutaZonaClinica>,
}

pub fn validar_mapa(mapa: &MapaDeLima) -> ValidacionDelMapa {
    let error = mapa.validar().err().map(|e| e.to_string());
    let grafo = GrafoDeLima::desde_mapa(mapa);
    let rutas = mapa
        .zonas
        .iter()
        .flat_map(|z| mapa.clinicas.iter().map(move |c| (z, c)))
        .map(|(z, c)| {
            let ruta = grafo.ruta(z.nodo, c.nodo).ok();
            RutaZonaClinica {
                zona: z.id.0,
                distrito: z.distrito.clone(),
                clinica: c.id.0.clone(),
                nombre_clinica: c.nombre.clone(),
                costo_s: ruta.as_ref().map(|r| r.costo_s),
                nodos: ruta.map_or(0, |r| r.nodos.len()),
            }
        })
        .collect();
    ValidacionDelMapa {
        valido: error.is_none(),
        error,
        nodos: mapa.nodos.len(),
        aristas: mapa.aristas.len(),
        aristas_cerradas: mapa.aristas.iter().filter(|a| !a.abierta).count(),
        rutas,
    }
}
