use crate::{
    mochila::{aproximar, Cartera, ErrorDeTriajeAproximado, Estimacion},
    validacion::prioridad_validada,
    PriorizadorBase,
};
use lima_contratos::{puertos::PriorizadorDeIncidentes, Doctrina, Incidente, IncidenteId};
use std::{
    cmp::Reverse,
    collections::{BTreeMap, BTreeSet},
};

/// Costos y presupuesto son suministrados: no se inventa una flota o un tiempo clínico.
#[derive(Debug, Clone)]
pub struct ConfiguracionTriaje {
    pub(crate) presupuesto: u64,
    pub(crate) estimaciones: BTreeMap<IncidenteId, Estimacion>,
}
impl ConfiguracionTriaje {
    pub fn nueva(presupuesto: u64, casos: Vec<Estimacion>) -> Result<Self, ErrorDeTriajeAproximado> {
        aproximar(&casos, presupuesto)?;
        Ok(Self { presupuesto, estimaciones: casos.into_iter().map(|c| (c.id.clone(), c)).collect() })
    }
}

pub struct EvaluacionTriaje {
    pub orden: Vec<(IncidenteId, f32)>,
    pub cartera: Cartera,
}

pub struct PriorizadorAproximado<'a> {
    doctrina: &'a Doctrina,
    config: &'a ConfiguracionTriaje,
}
impl<'a> PriorizadorAproximado<'a> {
    pub fn nuevo(doctrina: &'a Doctrina, config: &'a ConfiguracionTriaje) -> Self {
        Self { doctrina, config }
    }

    pub fn evaluar(&self, cola: &[Incidente]) -> Result<EvaluacionTriaje, ErrorDeTriajeAproximado> {
        let validos: Vec<_> = cola.iter().filter(|i| prioridad_validada(i, self.doctrina).is_ok()).collect();
        let casos: Vec<_> = validos
            .iter()
            .map(|i| {
                self.config
                    .estimaciones
                    .get(&i.id)
                    .cloned()
                    .ok_or_else(|| ErrorDeTriajeAproximado::SinEstimacion(i.id.0.clone()))
            })
            .collect::<Result<_, _>>()?;
        let cartera = aproximar(&casos, self.config.presupuesto)?;
        let elegidos: BTreeSet<_> = cartera.seleccionados.iter().collect();
        let mut indices: Vec<_> = validos.iter().enumerate().collect();
        // La recomendación de cartera NO autoriza degradar una prioridad clínica superior.
        indices.sort_by_key(|(n, i)| {
            (
                Reverse(self.doctrina.prioridad_base(i)),
                !elegidos.contains(&i.id),
                self.config.estimaciones[&i.id].costo,
                *n,
            )
        });
        let orden = indices
            .into_iter()
            .map(|(_, i)| (i.id.clone(), f32::from(self.doctrina.prioridad_base(i)) / 5.0))
            .collect();
        Ok(EvaluacionTriaje { orden, cartera })
    }
}
impl PriorizadorDeIncidentes for PriorizadorAproximado<'_> {
    fn priorizar(&self, cola: &[Incidente]) -> Vec<(IncidenteId, f32)> {
        self.evaluar(cola)
            .map(|e| e.orden)
            .unwrap_or_else(|_| PriorizadorBase::nuevo(self.doctrina).priorizar(cola))
    }
}
