use crate::error::ErrorDeEjecucion;
use lima_contratos::Mensaje;

/// Instante en milisegundos enteros, igual que el simulador (evita comparar `f64`).
pub(crate) fn en_ms(segundos: f64) -> u64 {
    (segundos * 1000.0).round().max(0.0) as u64
}

/// Orden canónico: por `t`, luego por `origen` y luego por el JSON del mensaje.
/// Sirve para comparar el registro del ejecutor con el del simulador sin depender
/// del orden entre agentes.
pub fn ordenar_canonico(mensajes: Vec<Mensaje>) -> Result<Vec<Mensaje>, ErrorDeEjecucion> {
    let mut con_clave = Vec::with_capacity(mensajes.len());
    for m in mensajes {
        let clave = (en_ms(m.t), m.origen.clone(), serde_json::to_string(&m)?);
        con_clave.push((clave, m));
    }
    con_clave.sort_by(|a, b| a.0.cmp(&b.0));
    Ok(con_clave.into_iter().map(|(_, m)| m).collect())
}
