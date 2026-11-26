use crate::{ActualizacionViva, ErrorDeAguila, SesionViva};

impl SesionViva {
    pub async fn avanzar(&mut self, id: &str, dt: f64) -> Result<ActualizacionViva, ErrorDeAguila> {
        self.comprobar(id)?;
        if !dt.is_finite() || dt < 0.0 {
            return Err(ErrorDeAguila::FueraDeRango("paso inválido".into()));
        }
        let desde = self.registro().len();
        let hasta = (self.motor.ahora_s() + dt).min(self.escenario.duracion_s);
        if let Err(e) = self.motor.avanzar(hasta).await {
            self.corriendo = false;
            self.fallada = true;
            return Err(e.into());
        }
        if self.motor.terminada() {
            self.corriendo = false;
        }
        Ok(self.paquete(desde))
    }
    pub fn iniciar(&mut self, id: &str) -> Result<ActualizacionViva, ErrorDeAguila> {
        self.comprobar(id)?;
        self.corriendo = !self.motor.terminada();
        Ok(self.paquete(self.registro().len()))
    }
    pub fn pausar(&mut self, id: &str) -> Result<ActualizacionViva, ErrorDeAguila> {
        self.comprobar(id)?;
        self.corriendo = false;
        Ok(self.paquete(self.registro().len()))
    }
    pub fn fijar_velocidad(&mut self, id: &str, v: f64) -> Result<ActualizacionViva, ErrorDeAguila> {
        self.comprobar(id)?;
        if !(v.is_finite() && v > 0.0 && v <= crate::reproductor::VELOCIDAD_MAXIMA) {
            return Err(ErrorDeAguila::FueraDeRango("velocidad inválida".into()));
        }
        self.velocidad = v;
        Ok(self.paquete(self.registro().len()))
    }
    pub async fn tic(&mut self, dt: f64) -> Result<Option<ActualizacionViva>, ErrorDeAguila> {
        if !self.corriendo {
            return Ok(None);
        }
        let id = self.id.clone();
        Ok(Some(self.avanzar(&id, dt * self.velocidad).await?))
    }
    /// Crea época nueva y retira las tareas de la anterior al sustituirla.
    pub async fn reiniciar(&mut self, id: &str) -> Result<(), ErrorDeAguila> {
        if id != self.id {
            return Err(ErrorDeAguila::SesionAntigua);
        }
        let nueva =
            Self::con_datos(self.escenario.clone(), self.mapa.clone(), self.doctrina.clone(), 64).await?;
        let anterior = std::mem::replace(self, nueva);
        anterior.cerrar().await?;
        Ok(())
    }
}
