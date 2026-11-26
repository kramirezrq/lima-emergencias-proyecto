//! `MapaDeLima` a GeoJSON para MapLibre. Coordenadas en [lon, lat] (RFC 7946).

use lima_contratos::mapa::Nodo;
use lima_contratos::{MapaDeLima, NodoId};
use serde::Serialize;
use serde_json::{json, Value};
use std::collections::HashMap;

/// Desde esta velocidad una calle se dibuja como vía mayor.
pub const VEL_VIA_MAYOR_KMH: f64 = 50.0;

/// Fuentes estáticas del mapa: se envían una sola vez.
#[derive(Debug, Clone, Serialize)]
pub struct CapasDelMapa {
    pub calles: Value,
    pub zonas: Value,
    pub clinicas: Value,
    /// [oeste, sur, este, norte].
    pub limites: [f64; 4],
    pub atribucion: String,
}

pub fn capas_del_mapa(mapa: &MapaDeLima) -> CapasDelMapa {
    let nodos: HashMap<NodoId, &Nodo> = mapa.nodos.iter().map(|n| (n.id, n)).collect();
    let punto = |id: &NodoId| nodos.get(id).map(|n| json!([n.lon, n.lat]));
    let calles = mapa.aristas.iter().filter_map(|a| {
        let (u, v) = (punto(&a.u)?, punto(&a.v)?);
        Some(rasgo(json!({"type": "LineString", "coordinates": [u, v]}),
            json!({"id": a.id.0, "mayor": a.vel_kmh >= VEL_VIA_MAYOR_KMH, "vel_kmh": a.vel_kmh, "abierta": a.abierta})))
    });
    let zonas = mapa.zonas.iter().filter_map(|z| {
        Some(rasgo(json!({"type": "Point", "coordinates": punto(&z.nodo)?}), json!({"id": z.id.0, "distrito": z.distrito})))
    });
    let clinicas = mapa.clinicas.iter().filter_map(|c| {
        Some(rasgo(json!({"type": "Point", "coordinates": punto(&c.nodo)?}),
            json!({"id": c.id.0, "nombre": c.nombre, "camas": c.camas})))
    });
    CapasDelMapa {
        calles: coleccion(calles),
        zonas: coleccion(zonas),
        clinicas: coleccion(clinicas),
        limites: limites(&mapa.nodos),
        atribucion: "© OpenStreetMap contributors".into(),
    }
}

fn rasgo(geometria: Value, propiedades: Value) -> Value {
    json!({"type": "Feature", "geometry": geometria, "properties": propiedades})
}

fn coleccion(rasgos: impl Iterator<Item = Value>) -> Value {
    json!({"type": "FeatureCollection", "features": rasgos.collect::<Vec<_>>()})
}

fn limites(nodos: &[Nodo]) -> [f64; 4] {
    nodos.iter().fold([f64::MAX, f64::MAX, f64::MIN, f64::MIN], |[o, s, e, n], p| {
        [o.min(p.lon), s.min(p.lat), e.max(p.lon), n.max(p.lat)]
    })
}
