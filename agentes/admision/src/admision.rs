use crate::{validacion, ErrorAdmision};
use lima_contratos::*;
use std::collections::{BTreeSet, VecDeque};

/// Datos confirmados por el controlador, no por campos inventados por el LLM.
#[derive(Debug, Clone)]
pub struct Llamada {
    pub id: IncidenteId,
    pub distrito: String,
    /// Marca explícita de simulación/operador; no es un detector automático de fraude.
    pub falsa_confirmada: bool,
}

#[derive(Default)]
pub struct Admision {
    pub(crate) terminadas: BTreeSet<IncidenteId>,
    pub(crate) pendientes: VecDeque<Evento>,
}

impl Admision {
    pub(crate) fn comprobar_llamada(&self, llamada: &Llamada) -> Result<(), ErrorAdmision> {
        if llamada.id.0.trim().is_empty() || self.terminadas.contains(&llamada.id) {
            return Err(ErrorAdmision::Identificador);
        }
        Ok(())
    }
    pub(crate) fn descartar_falsa(&mut self, llamada: &Llamada) -> bool {
        if !llamada.falsa_confirmada {
            return false;
        }
        self.terminadas.insert(llamada.id.clone());
        self.pendientes
            .push_back(Evento::LlamadaDescartada { motivo: "falsa confirmada por el controlador".into() });
        true
    }
    /// Borrador directo confirmado por el controlador; idéntica validación que el audio.
    pub fn admitir_borrador(
        &mut self,
        llamada: &Llamada,
        borrador: IncidenteBorrador,
        ctx: &Contexto,
    ) -> Result<(), ErrorAdmision> {
        self.comprobar_llamada(llamada)?;
        if self.descartar_falsa(llamada) {
            return Ok(());
        }
        let incidente = validacion::incidente(llamada, borrador, ctx)?;
        self.terminadas.insert(llamada.id.clone());
        self.pendientes.push_back(Evento::IncidenteReportado { incidente });
        Ok(())
    }
    pub(crate) fn pedir_repetir(&mut self, error: ErrorAdmision) -> Result<(), ErrorAdmision> {
        self.pendientes.push_back(Evento::LlamadaDescartada { motivo: error.to_string() });
        Err(error)
    }
}

impl Agente for Admision {
    fn id(&self) -> AgenteId {
        AgenteId::nuevo("admision")
    }
    fn escucha(&self, _evento: &Evento) -> bool {
        false
    }
    // No existe un evento de audio en el contrato; rechazar entradas del bus no consume la cola.
    fn manejar(&mut self, _entrada: &Mensaje, _ctx: &Contexto) -> Vec<Evento> {
        Vec::new()
    }
    fn al_tick(&mut self, _ctx: &Contexto) -> Vec<Evento> {
        self.pendientes.drain(..).collect()
    }
}
