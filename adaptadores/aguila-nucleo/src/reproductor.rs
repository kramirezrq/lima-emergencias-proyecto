//! Reproducción del registro de un escenario con reloj y velocidad.
//!
//! En el Hito 0 `Simulador::ejecutar` corre hasta el final: el reproductor entrega ese registro
//! ya calculado según avanza un reloj de reproducción. El plan en vivo llega en el Hito 1.

use crate::datos::Datos;
use crate::error::ErrorDeAguila;
use lima_contratos::Mensaje;
use lima_falsos::{ClinicaFalsa, TriajeFalso};
use lima_simulador::{Escenario, Simulador};
use serde::Serialize;

/// Corre el escenario con los falsos del Hito 0, igual que `simulador/tests/escenarios.rs`.
pub fn correr(escenario: &Escenario, datos: &Datos) -> Result<Vec<Mensaje>, ErrorDeAguila> {
    let mut sim = Simulador::nuevo(&datos.mapa_escenarios, &datos.doctrina, escenario.tick_s, escenario.duracion_s);
    sim.registrar(Box::new(TriajeFalso::default()));
    for c in &escenario.clinicas {
        sim.registrar(Box::new(ClinicaFalsa::nueva(&c.id, c.libres, c.derivar_a.as_deref())));
    }
    escenario.entradas.iter().cloned().for_each(|m| sim.inyectar(m));
    Ok(sim.ejecutar()?)
}

pub const VELOCIDAD_MAXIMA: f64 = 100.0;

/// Estado del reloj que la interfaz muestra (`aguila://reloj`).
#[derive(Debug, Clone, Copy, PartialEq, Serialize)]
pub struct Reloj {
    pub t: f64,
    pub duracion_s: f64,
    pub velocidad: f64,
    pub corriendo: bool,
    pub terminado: bool,
}

pub struct Reproductor {
    registro: Vec<Mensaje>,
    cursor: usize,
    t: f64,
    duracion_s: f64,
    velocidad: f64,
    corriendo: bool,
}

impl Reproductor {
    pub fn nuevo(registro: Vec<Mensaje>, duracion_s: f64) -> Self {
        Self { registro, cursor: 0, t: 0.0, duracion_s, velocidad: 10.0, corriendo: false }
    }

    pub fn iniciar(&mut self) { self.corriendo = !self.terminado(); }

    pub fn pausar(&mut self) { self.corriendo = false; }

    /// Vuelve a t = 0 sin perder la velocidad elegida.
    pub fn reiniciar(&mut self) {
        self.cursor = 0;
        self.t = 0.0;
        self.corriendo = false;
    }

    pub fn fijar_velocidad(&mut self, velocidad: f64) -> Result<(), ErrorDeAguila> {
        if !(velocidad > 0.0 && velocidad <= VELOCIDAD_MAXIMA) {
            return Err(ErrorDeAguila::FueraDeRango(format!("velocidad {velocidad}; debe estar en (0, {VELOCIDAD_MAXIMA}]")));
        }
        self.velocidad = velocidad;
        Ok(())
    }

    /// Avanza `dt` segundos de simulación y devuelve los mensajes alcanzados, en orden.
    pub fn avanzar(&mut self, dt_s: f64) -> Vec<Mensaje> {
        self.t = (self.t + dt_s.max(0.0)).min(self.duracion_s);
        let desde = self.cursor;
        while self.cursor < self.registro.len() && self.registro[self.cursor].t <= self.t {
            self.cursor += 1;
        }
        if self.terminado() { self.corriendo = false; }
        self.registro[desde..self.cursor].to_vec()
    }

    /// Un paso del reloj de pared: avanza `dt_pared_s × velocidad` si está corriendo.
    pub fn tic(&mut self, dt_pared_s: f64) -> Vec<Mensaje> {
        if !self.corriendo { return Vec::new(); }
        self.avanzar(dt_pared_s * self.velocidad)
    }

    pub fn terminado(&self) -> bool { self.t >= self.duracion_s && self.cursor == self.registro.len() }

    pub fn reloj(&self) -> Reloj {
        Reloj { t: self.t, duracion_s: self.duracion_s, velocidad: self.velocidad, corriendo: self.corriendo, terminado: self.terminado() }
    }

    /// Mensajes ya entregados a la interfaz.
    pub fn emitidos(&self) -> &[Mensaje] { &self.registro[..self.cursor] }

    pub fn registro(&self) -> &[Mensaje] { &self.registro }
}
