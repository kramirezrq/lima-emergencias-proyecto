use crate::{Bomberos, ErrorBomberos};
use lima_contratos::{Evento, IncidenteId};

impl Bomberos {
    /// Fin confirmado por el controlador; llegada por GPS no es fin de atención.
    pub fn finalizar_atencion(&mut self, incidente: &IncidenteId) -> Result<bool, ErrorBomberos> {
        let id = self.unidad.clone().ok_or(ErrorBomberos::SinUnidad)?;
        if self.viaje.is_none() || !self.ultima_posicion.is_some_and(|p| p.restante_m == 0.0) {
            return Ok(false);
        }
        {
            let mut control = self.central()?;
            let unidad = control
                .unidades
                .get_mut(&id)
                .ok_or_else(|| ErrorBomberos::UnidadDesconocida(id.0.clone()))?;
            if !unidad.disponible || unidad.incidente.as_ref() != Some(incidente) {
                return Ok(false);
            }
            unidad.incidente = None;
            control.planes.remove(&id);
            control.atendidas.insert((id, incidente.clone()));
        }
        self.viaje = None;
        self.ultima_posicion = None;
        Ok(true)
    }

    pub fn averiar(&mut self, causa: &str) -> Result<Vec<Evento>, ErrorBomberos> {
        if causa.trim().is_empty() {
            return Err(ErrorBomberos::Configuracion("causa vacía".into()));
        }
        let id = self.unidad.clone().ok_or(ErrorBomberos::SinUnidad)?;
        if !self.marcar_averiada(&id)? {
            return Ok(Vec::new());
        }
        Ok(vec![Evento::UnidadAveriada { unidad: id, causa: causa.into() }])
    }
}
