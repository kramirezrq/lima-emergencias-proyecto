//! Validación local de E6; no modifica ni completa los contratos del profesor.
use lima_contratos::{Doctrina, Incidente};
use thiserror::Error;

#[derive(Debug, Error)]
pub(crate) enum ErrorDeTriaje {
    #[error("el instante debe ser finito y no negativo")]
    Instante,
    #[error("gravedad fuera de 1..=5")]
    Gravedad,
    #[error("nivel de emergencia fuera del rango de la doctrina")]
    NivelEmergencia,
    #[error("prioridad base fuera de 1..=5")]
    PrioridadBase,
}

pub(crate) fn validar_instante(t: f64) -> Result<(), ErrorDeTriaje> {
    if !t.is_finite() || t < 0.0 {
        return Err(ErrorDeTriaje::Instante);
    }
    Ok(())
}

pub(crate) fn prioridad_validada(
    incidente: &Incidente,
    doctrina: &Doctrina,
) -> Result<u8, ErrorDeTriaje> {
    if !(1..=5).contains(&incidente.gravedad) {
        return Err(ErrorDeTriaje::Gravedad);
    }
    if !(1..=doctrina.reglas.nivel_emergencia_max_simulado).contains(&incidente.nivel_emergencia) {
        return Err(ErrorDeTriaje::NivelEmergencia);
    }
    let base = doctrina.prioridad_base(incidente);
    if !(1..=5).contains(&base) {
        return Err(ErrorDeTriaje::PrioridadBase);
    }
    Ok(base)
}
