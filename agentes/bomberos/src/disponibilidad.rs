use crate::ErrorBomberos;
use lima_contratos::{TipoUnidad, Unidad, UnidadId};
use std::collections::BTreeSet;

/// Muestra sin reemplazo: la semilla elige cuáles; round(n*p) fija cuántas.
pub(crate) fn seleccionar(
    unidades: &[Unidad],
    tasa: f32,
    semilla: u64,
) -> Result<BTreeSet<UnidadId>, ErrorBomberos> {
    if !tasa.is_finite() || !(0.0..=1.0).contains(&tasa) {
        return Err(ErrorBomberos::TasaInvalida);
    }
    let mut ids: Vec<_> =
        unidades.iter().filter(|u| u.tipo == TipoUnidad::Bomberos).map(|u| u.id.clone()).collect();
    ids.sort();
    let cantidad = (ids.len() as f64 * f64::from(tasa)).round() as usize;
    let mut estado = semilla;
    for i in (1..ids.len()).rev() {
        estado = estado.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
        ids.swap(i, (estado % (i as u64 + 1)) as usize);
    }
    Ok(ids.into_iter().take(cantidad).collect())
}
