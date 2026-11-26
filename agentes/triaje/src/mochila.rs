//! Mochila0/1: greedy por densidad más el mejor elemento, garantía de valor1/2.
use lima_contratos::IncidenteId;
use std::collections::BTreeSet;
use thiserror::Error;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Estimacion {
    pub id: IncidenteId,
    /// Esfuerzo de servicio estimado, en unidades enteras de un mismo recurso.
    pub costo: u64,
    /// Utilidad operacional explícita; no sustituye la prioridad clínica.
    pub valor: u64,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Cartera {
    pub seleccionados: Vec<IncidenteId>,
    pub costo: u64,
    pub valor: u128,
    pub presupuesto: u64,
}

#[derive(Debug, Clone, PartialEq, Eq, Error)]
pub enum ErrorDeTriajeAproximado {
    #[error("se admiten como máximo4096 estimaciones")]
    Demasiados,
    #[error("estimación inválida o duplicada: {0}")]
    EstimacionInvalida(String),
    #[error("falta estimación para {0}; se conserva la prioridad base")]
    SinEstimacion(String),
}

pub fn aproximar(casos: &[Estimacion], presupuesto: u64) -> Result<Cartera, ErrorDeTriajeAproximado> {
    if casos.len() > 4096 {
        return Err(ErrorDeTriajeAproximado::Demasiados);
    }
    let mut ids = BTreeSet::new();
    for c in casos {
        if c.id.0.trim().is_empty() || c.costo == 0 || c.valor == 0 || !ids.insert(&c.id) {
            return Err(ErrorDeTriajeAproximado::EstimacionInvalida(c.id.0.clone()));
        }
    }
    let mut candidatos: Vec<_> = casos.iter().filter(|c| c.costo <= presupuesto).collect();
    // Productosu128: no dividir ni perder precisión al comparar densidadesu64.
    candidatos.sort_by(|a, b| {
        (u128::from(b.valor) * u128::from(a.costo))
            .cmp(&(u128::from(a.valor) * u128::from(b.costo)))
            .then_with(|| a.id.cmp(&b.id))
    });
    let mut plan = Cartera { seleccionados: Vec::new(), costo: 0, valor: 0, presupuesto };
    let mut restante = presupuesto;
    for c in &candidatos {
        if c.costo <= restante {
            restante -= c.costo;
            plan.costo += c.costo;
            plan.valor += u128::from(c.valor);
            plan.seleccionados.push(c.id.clone());
        }
    }
    if let Some(mejor) = candidatos.iter().max_by(|a, b| a.valor.cmp(&b.valor).then_with(|| b.id.cmp(&a.id)))
    {
        if u128::from(mejor.valor) > plan.valor {
            plan.seleccionados = vec![mejor.id.clone()];
            plan.costo = mejor.costo;
            plan.valor = u128::from(mejor.valor);
        }
    }
    plan.seleccionados.sort();
    Ok(plan)
}
