//! Traducción de la configuración del guion a la red de E9, sin destinos prefabricados.
use crate::ErrorDeAguila;
use agente_clinicas::{Clinicas, RedDeClinicas};
use lima_contratos::{ClinicaId, MapaDeLima};
use lima_simulador::Escenario;
use std::collections::BTreeSet;

fn error(mensaje: String) -> ErrorDeAguila {
    ErrorDeAguila::ConfiguracionViva(format!("red clínica: {mensaje}"))
}

/// Los enlaces son referencias a clínicas reales, nunca órdenes de transporte ni reservas.
pub(crate) fn comprobar(e: &Escenario) -> Result<(), ErrorDeAguila> {
    let mut ids = BTreeSet::new();
    for c in &e.clinicas {
        if c.id.trim().is_empty() || !ids.insert(&c.id) {
            return Err(error(format!("clínica vacía o duplicada: {}", c.id)));
        }
        if let Some(destino) = &c.derivar_a {
            if destino.trim().is_empty() || destino == &c.id {
                return Err(error(format!("enlace inválido {} → {destino}", c.id)));
            }
        }
    }
    Ok(())
}

pub(crate) fn crear(e: &Escenario, mapa: &MapaDeLima) -> Result<Clinicas, ErrorDeAguila> {
    comprobar(e)?;
    let config: Vec<_> = e
        .clinicas
        .iter()
        .map(|c| (ClinicaId::nuevo(&c.id), c.libres))
        .collect();
    let en_mapa = |id: &str| mapa.clinicas.iter().any(|c| c.id.0 == id);
    for c in &e.clinicas {
        if !en_mapa(&c.id) {
            return Err(error(format!("{} no existe en el mapa", c.id)));
        }
        if let Some(a) = c.derivar_a.as_deref().filter(|a| !en_mapa(a)) {
            return Err(error(format!(
                "{} deriva a una clínica desconocida: {a}",
                c.id
            )));
        }
    }
    let red = RedDeClinicas::con_camas(mapa, &config).map_err(|e| error(e.to_string()))?;
    for c in &e.clinicas {
        if let Some(a) = &c.derivar_a {
            if !red
                .tiempo(&ClinicaId::nuevo(&c.id), &ClinicaId::nuevo(a))
                .is_finite()
            {
                return Err(error(format!("sin ruta clínica {} → {a}", c.id)));
            }
        }
    }
    // E9 decide con su algoritmo normal por especialidad, cupo, tiempo y visitadas.
    // derivar_a sólo declara un enlace que la red puede atender; no fuerza al destino
    // si está lleno, ni tiene prioridad sobre una clínica más cercana con cupo.
    Ok(Clinicas::con_camas(config))
}
