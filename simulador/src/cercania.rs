//! Cuál de las unidades libres queda más cerca de un nodo, en línea recta.
use lima_contratos::{Contexto, NodoId, Unidad};

/// Posición de la unidad más cercana a `destino` dentro de `libres`; `None` si no hay ninguna
/// o si el nodo no está en el mapa.
pub(crate) fn mas_cercana(libres: &[Unidad], destino: NodoId, ctx: &Contexto) -> Option<usize> {
    let punto = |nodo: NodoId| {
        let encontrado = ctx.mapa.nodos.iter().find(|n| n.id == nodo);
        encontrado.map(|n| (n.lat, n.lon))
    };
    let (lat, lon) = punto(destino)?;
    let distancia = |u: &Unidad| {
        let (a, b) = punto(u.nodo).unwrap_or((lat, lon));
        (a - lat).powi(2) + (b - lon).powi(2)
    };
    let candidatas = libres.iter().enumerate();
    candidatas
        .min_by(|x, y| distancia(x.1).total_cmp(&distancia(y.1)))
        .map(|(i, _)| i)
}
