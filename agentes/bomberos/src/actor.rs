use crate::{
    control::ControlFlota,
    viaje::{Posicion, Viaje},
    ErrorBomberos,
};
use lima_contratos::*;
use std::sync::{Arc, Mutex, MutexGuard};

/// Un miembro por máquina; unidad=None es el único observador de déficit del grupo.
pub struct Bomberos {
    pub(crate) unidad: Option<UnidadId>,
    pub(crate) control: Arc<Mutex<ControlFlota>>,
    pub(crate) viaje: Option<Viaje>,
    pub(crate) ultima_posicion: Option<Posicion>,
    pub(crate) ultima_gps_s: f64,
    pub(crate) ultimo_tiempo_s: f64,
    pub(crate) indisponibilidad_avisada: bool,
    pub(crate) error: Option<ErrorBomberos>,
}

impl Default for Bomberos {
    fn default() -> Self {
        Self::miembro(Arc::new(Mutex::new(ControlFlota::default())), None)
    }
}

impl Bomberos {
    pub(crate) fn miembro(control: Arc<Mutex<ControlFlota>>, unidad: Option<UnidadId>) -> Self {
        Self {
            unidad,
            control,
            viaje: None,
            ultima_posicion: None,
            ultima_gps_s: f64::NEG_INFINITY,
            ultimo_tiempo_s: f64::NEG_INFINITY,
            indisponibilidad_avisada: false,
            error: None,
        }
    }
    pub fn unidad_id(&self) -> Option<&UnidadId> {
        self.unidad.as_ref()
    }
    pub fn ultimo_error(&self) -> Option<&ErrorBomberos> {
        self.error.as_ref()
    }
    pub(crate) fn central(&self) -> Result<MutexGuard<'_, ControlFlota>, ErrorBomberos> {
        self.control.lock().map_err(|_| ErrorBomberos::ControlNoDisponible)
    }
    pub(crate) fn validar_contexto(&mut self, ctx: &Contexto) -> Result<(), ErrorBomberos> {
        if !ctx.ahora_s.is_finite() || ctx.ahora_s < 0.0 || ctx.ahora_s < self.ultimo_tiempo_s {
            return Err(ErrorBomberos::RutaInvalida);
        }
        if !ctx.doctrina.enlace.silencio_max_s.is_finite() {
            return Err(ErrorBomberos::Doctrina("silencio máximo no finito".into()));
        }
        ctx.doctrina.validar().map_err(|e| ErrorBomberos::Doctrina(e.to_string()))?;
        self.ultimo_tiempo_s = ctx.ahora_s;
        Ok(())
    }
    fn resultado(&mut self, resultado: Result<Vec<Evento>, ErrorBomberos>) -> Vec<Evento> {
        match resultado {
            Ok(eventos) => {
                self.error = None;
                eventos
            }
            Err(error) => {
                self.error = Some(error);
                Vec::new()
            }
        }
    }
    fn recibir(&mut self, entrada: &Mensaje, ctx: &Contexto) -> Result<Vec<Evento>, ErrorBomberos> {
        self.validar_contexto(ctx)?;
        if self.gestionar_cancelacion(entrada, ctx)? {
            return Ok(Vec::new());
        }
        if let Evento::UnidadAveriada { unidad, causa } = &entrada.evento {
            if causa.trim().is_empty() {
                return Err(ErrorBomberos::Configuracion("causa vacía".into()));
            }
            self.marcar_averiada(unidad)?;
            return Ok(Vec::new());
        }
        if entrada.origen == "consenso" && matches!(entrada.evento, Evento::Deficit { .. }) {
            self.deficit_ya_notificado(&entrada.evento)?;
            return Ok(Vec::new());
        }
        let Evento::UnidadAsignada { unidad, incidente, plan_id, .. } = &entrada.evento else {
            return Ok(Vec::new());
        };
        self.comprobar_plan(*plan_id)?;
        if let Some(propia) = &self.unidad {
            if propia != unidad {
                return Ok(Vec::new());
            }
            let eventos = self.iniciar(incidente, ctx)?;
            self.vincular_plan(incidente, *plan_id)?;
            return Ok(eventos);
        }
        let mut control = self.central()?;
        if !control.unidades.contains_key(unidad) {
            return Err(ErrorBomberos::UnidadDesconocida(unidad.0.clone()));
        }
        control.cerrar_lote(incidente)?;
        Ok(Vec::new())
    }
}

impl Agente for Bomberos {
    fn id(&self) -> AgenteId {
        match &self.unidad {
            Some(id) => AgenteId::nuevo(&format!("bomberos:{id}")),
            None => AgenteId::nuevo("bomberos"),
        }
    }
    fn escucha(&self, evento: &Evento) -> bool {
        matches!(
            evento,
            Evento::PlanInvalidado { .. }
                | Evento::UnidadAsignada { .. }
                | Evento::CalleCerrada { .. }
                | Evento::CalleReabierta { .. }
                | Evento::UnidadAveriada { .. }
                | Evento::Deficit { .. }
        )
    }
    fn manejar(&mut self, entrada: &Mensaje, ctx: &Contexto) -> Vec<Evento> {
        let salida = self.recibir(entrada, ctx);
        self.resultado(salida)
    }
    fn al_tick(&mut self, ctx: &Contexto) -> Vec<Evento> {
        let salida = self.tick(ctx);
        self.resultado(salida)
    }
}
