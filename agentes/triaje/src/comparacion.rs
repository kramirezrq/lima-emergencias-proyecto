//! Métricas de un lote simultáneo, un recurso y costos heterogéneos declarados.
//! No son rutas físicas ni la función atender de servicio uniforme del núcleo.
use crate::{mochila::aproximar, ErrorDeTriajeAproximado, Estimacion};
use lima_contratos::IncidenteId;
use std::collections::{BTreeMap, BTreeSet};

#[derive(Debug, Clone, PartialEq)]
pub struct AtencionEstimada {
    pub id: IncidenteId,
    pub inicio: u128,
    pub fin: u128,
}
#[derive(Debug, Clone, PartialEq)]
pub struct Medicion {
    pub atenciones: Vec<AtencionEstimada>,
    pub espera_media: f64,
    pub respuesta_media: f64,
    pub respuesta_ponderada: f64,
}

/// Todos los trabajos deben terminar exactamente una vez: no mejora la media descartando lentos.
pub fn medir(orden: &[IncidenteId], casos: &[Estimacion]) -> Result<Medicion, ErrorDeTriajeAproximado> {
    aproximar(casos, 0)?;
    let estimaciones: BTreeMap<_, _> = casos.iter().map(|c| (&c.id, c)).collect();
    let mut vistos = BTreeSet::new();
    if orden.len() != casos.len()
        || orden.iter().any(|id| !estimaciones.contains_key(id) || !vistos.insert(id))
    {
        return Err(ErrorDeTriajeAproximado::EstimacionInvalida("orden incompleto o duplicado".into()));
    }
    let mut reloj = 0u128;
    let mut atenciones = Vec::new();
    let mut espera = 0u128;
    let mut respuesta = 0u128;
    let mut ponderada = 0f64;
    let mut valor = 0u128;
    for id in orden {
        let c = estimaciones[id];
        let inicio = reloj;
        reloj += u128::from(c.costo);
        espera += inicio;
        respuesta += reloj;
        ponderada += reloj as f64 * c.valor as f64;
        valor += u128::from(c.valor);
        atenciones.push(AtencionEstimada { id: id.clone(), inicio, fin: reloj });
    }
    let n = casos.len().max(1) as f64;
    Ok(Medicion {
        atenciones,
        espera_media: espera as f64 / n,
        respuesta_media: respuesta as f64 / n,
        respuesta_ponderada: if valor == 0 { 0.0 } else { ponderada / valor as f64 },
    })
}
