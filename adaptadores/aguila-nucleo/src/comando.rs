//! Puerto del Comandante (E8): lo único que Águila publica.
//!
//! Cada decisión se valida contra el estado de los planes (derivado del registro) y contra
//! `reglas.requiere_aprobacion` y `reglas.permitir_invalidar_plan_aprobado` de la doctrina.

use lima_contratos::doctrina::Reglas;
use lima_contratos::{Evento, Mensaje, PlanId};
use serde::Serialize;
use std::collections::BTreeMap;
use thiserror::Error;

pub const ORIGEN_COMANDANTE: &str = "comandante";

#[derive(Debug, Error, PartialEq)]
pub enum ErrorDeComando {
    #[error("el plan {0} no se ha propuesto")]
    PlanDesconocido(u32),
    #[error("el plan {0} ya no está propuesto")]
    NoEstaPropuesto(u32),
    #[error("el plan {0} no está aprobado")]
    NoEstaAprobado(u32),
    #[error("la doctrina no pide aprobación (reglas.requiere_aprobacion = false)")]
    SinAprobacion,
    #[error("la doctrina no permite invalidar un plan aprobado")]
    InvalidarProhibido,
    #[error("el motivo es obligatorio")]
    MotivoVacio,
    #[error("plan en vivo desde H1: en el Hito 0 Águila reproduce un registro ya calculado")]
    PlanEnVivoDesdeH1,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum EstadoDePlan { Propuesto, Aprobado, Rechazado, Invalidado }

#[derive(Debug, Clone, PartialEq)]
pub enum Decision {
    Aprobar(PlanId),
    Rechazar(PlanId, String),
    Invalidar(PlanId, String),
}

/// Lo que puede hacer el Comandante. Devuelve el mensaje que hay que inyectar.
pub trait PuertoComandante {
    fn decidir(&mut self, decision: Decision) -> Result<Mensaje, ErrorDeComando>;

    fn aprobar(&mut self, plan: PlanId) -> Result<Mensaje, ErrorDeComando> { self.decidir(Decision::Aprobar(plan)) }

    fn rechazar(&mut self, plan: PlanId, motivo: &str) -> Result<Mensaje, ErrorDeComando> {
        self.decidir(Decision::Rechazar(plan, motivo.into()))
    }

    fn invalidar(&mut self, plan: PlanId, motivo: &str) -> Result<Mensaje, ErrorDeComando> {
        self.decidir(Decision::Invalidar(plan, motivo.into()))
    }
}

/// Estado de cada plan según los eventos del registro.
pub fn estados_de_planes(registro: &[Mensaje]) -> BTreeMap<PlanId, EstadoDePlan> {
    let mut planes = BTreeMap::new();
    for m in registro {
        let (id, estado) = match &m.evento {
            Evento::PlanPropuesto { plan } => (plan.plan_id, EstadoDePlan::Propuesto),
            Evento::PlanAprobado { plan_id } => (*plan_id, EstadoDePlan::Aprobado),
            Evento::PlanRechazado { plan_id, .. } => (*plan_id, EstadoDePlan::Rechazado),
            Evento::PlanInvalidado { plan_id, .. } => (*plan_id, EstadoDePlan::Invalidado),
            _ => continue,
        };
        planes.insert(id, estado);
    }
    planes
}

/// Implementación de referencia: valida y arma el mensaje con origen `comandante`.
pub struct Comandante<'a> {
    pub reglas: &'a Reglas,
    pub registro: &'a [Mensaje],
    pub ahora_s: f64,
}

impl PuertoComandante for Comandante<'_> {
    fn decidir(&mut self, decision: Decision) -> Result<Mensaje, ErrorDeComando> {
        let evento = validar(self.reglas, &estados_de_planes(self.registro), decision)?;
        Ok(Mensaje { t: self.ahora_s, origen: ORIGEN_COMANDANTE.into(), evento })
    }
}

fn validar(reglas: &Reglas, planes: &BTreeMap<PlanId, EstadoDePlan>, decision: Decision) -> Result<Evento, ErrorDeComando> {
    let estado = |id: PlanId| planes.get(&id).copied().ok_or(ErrorDeComando::PlanDesconocido(id.0));
    let motivo_lleno = |m: String| if m.trim().is_empty() { Err(ErrorDeComando::MotivoVacio) } else { Ok(m.trim().to_string()) };
    match decision {
        Decision::Aprobar(id) => {
            if !reglas.requiere_aprobacion { return Err(ErrorDeComando::SinAprobacion); }
            if estado(id)? != EstadoDePlan::Propuesto { return Err(ErrorDeComando::NoEstaPropuesto(id.0)); }
            Ok(Evento::PlanAprobado { plan_id: id })
        }
        Decision::Rechazar(id, motivo) => {
            if estado(id)? != EstadoDePlan::Propuesto { return Err(ErrorDeComando::NoEstaPropuesto(id.0)); }
            Ok(Evento::PlanRechazado { plan_id: id, motivo: motivo_lleno(motivo)? })
        }
        Decision::Invalidar(id, motivo) => {
            if !reglas.permitir_invalidar_plan_aprobado { return Err(ErrorDeComando::InvalidarProhibido); }
            if estado(id)? != EstadoDePlan::Aprobado { return Err(ErrorDeComando::NoEstaAprobado(id.0)); }
            Ok(Evento::PlanInvalidado { plan_id: id, motivo: motivo_lleno(motivo)? })
        }
    }
}
