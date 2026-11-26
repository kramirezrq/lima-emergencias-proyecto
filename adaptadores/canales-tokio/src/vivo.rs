//! Sesión incremental sobre el mismo bus y las mismas tareas de agentes reales.
use crate::{bus::Bus, ejecutor::Instante, orden::en_ms, Configuracion, ErrorDeEjecucion};
use lima_contratos::Mensaje;
use std::{collections::BTreeMap, time::Duration};
use tokio::task::JoinHandle;

pub struct EjecucionViva {
    bus: Option<Bus>,
    tareas: Vec<(String, JoinHandle<()>)>,
    lineas: BTreeMap<u64, Instante>,
    ahora_ms: u64,
    config: Configuracion,
    fallada: bool,
}

impl EjecucionViva {
    pub(crate) fn nueva(
        bus: Bus,
        tareas: Vec<(String, JoinHandle<()>)>,
        lineas: BTreeMap<u64, Instante>,
        config: Configuracion,
    ) -> Self {
        Self { bus: Some(bus), tareas, lineas, ahora_ms: 0, config, fallada: false }
    }

    pub fn registro(&self) -> &[Mensaje] {
        self.bus.as_ref().map_or(&[], Bus::registro)
    }
    pub fn ahora_s(&self) -> f64 {
        self.ahora_ms as f64 / 1000.0
    }
    pub fn terminada(&self) -> bool {
        self.ahora_ms >= en_ms(self.config.duracion_s) && self.lineas.is_empty()
    }
    fn bus(&mut self) -> Result<&mut Bus, ErrorDeEjecucion> {
        if self.fallada {
            return Err(ErrorDeEjecucion::SesionCerrada);
        }
        self.bus.as_mut().ok_or(ErrorDeEjecucion::SesionCerrada)
    }
    fn comprobar(&mut self, resultado: Result<(), ErrorDeEjecucion>) -> Result<(), ErrorDeEjecucion> {
        if resultado.is_err() {
            self.fallada = true;
            for (_, t) in &self.tareas {
                t.abort();
            }
        }
        resultado
    }
    async fn reposar(&mut self) -> Result<(), ErrorDeEjecucion> {
        let r = tokio::time::timeout(Duration::from_secs(2), self.bus()?.reposar()).await;
        self.comprobar(r.unwrap_or(Err(ErrorDeEjecucion::SinRespuesta)))
    }

    /// Tiempo absoluto, no reloj de pared; nunca permite retroceder ni saltarse ticks.
    pub async fn avanzar(&mut self, hasta_s: f64) -> Result<(), ErrorDeEjecucion> {
        if !hasta_s.is_finite() || hasta_s < self.ahora_s() || hasta_s > self.config.duracion_s {
            return Err(ErrorDeEjecucion::TiempoInvalido(format!("avance {hasta_s}")));
        }
        self.bus()?;
        let hasta = en_ms(hasta_s);
        while self.lineas.first_key_value().is_some_and(|(t, _)| *t <= hasta) {
            let (t, instante) = self.lineas.pop_first().expect("se comprobó la primera entrada");
            self.ahora_ms = t;
            let ahora = self.ahora_s();
            for mensaje in instante.entradas {
                let r = self.bus()?.publicar(mensaje, ahora).await;
                self.comprobar(r)?;
            }
            self.reposar().await?;
            if instante.tick {
                let r = self.bus()?.tick(ahora).await;
                self.comprobar(r)?;
                self.reposar().await?;
            }
        }
        self.ahora_ms = hasta;
        Ok(())
    }

    /// Entrada del puerto humano en el instante actual. No se reejecuta el historial.
    pub async fn inyectar_actual(&mut self, mensaje: Mensaje) -> Result<(), ErrorDeEjecucion> {
        if !mensaje.t.is_finite() || mensaje.t < 0.0 || en_ms(mensaje.t) != self.ahora_ms {
            return Err(ErrorDeEjecucion::TiempoInvalido("entrada fuera del instante actual".into()));
        }
        let ahora = self.ahora_s();
        let r = self.bus()?.publicar(mensaje, ahora).await;
        self.comprobar(r)?;
        self.reposar().await
    }

    pub async fn cerrar(mut self) -> Result<Vec<Mensaje>, ErrorDeEjecucion> {
        let bus = self.bus.take().ok_or(ErrorDeEjecucion::SesionCerrada)?;
        let tareas = std::mem::take(&mut self.tareas);
        bus.apagar(tareas).await
    }
}

impl Drop for EjecucionViva {
    fn drop(&mut self) {
        // Cancelar una operación o reemplazar la sesión no deja tareas con estado antiguo.
        for (_, tarea) in &self.tareas {
            tarea.abort();
        }
    }
}
