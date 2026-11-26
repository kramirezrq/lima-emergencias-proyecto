//! El estado muta bajo un mutex async, nunca un guard std::Mutex durante await.
use lima_aguila_nucleo::{ActualizacionViva, Catalogo, Datos, ErrorDeAguila, SesionViva};
use std::sync::atomic::{AtomicBool, Ordering};
use tauri::{AppHandle, Emitter};
use tokio::sync::{Mutex, MutexGuard};

pub struct Nucleo {
    pub cerrada: bool,
    pub catalogo: Catalogo,
    pub datos: Datos,
    pub sesion: Option<SesionViva>,
}
impl Nucleo {
    pub fn sesion(&mut self) -> Result<&mut SesionViva, ErrorDeAguila> {
        if self.cerrada {
            return Err(ErrorDeAguila::SinEscenario);
        }
        self.sesion.as_mut().ok_or(ErrorDeAguila::SinEscenario)
    }
}
pub struct Compartido {
    nucleo: Mutex<Nucleo>,
    cerrando: AtomicBool,
}
impl Compartido {
    pub fn nuevo() -> Result<Self, ErrorDeAguila> {
        Ok(Self {
            nucleo: Mutex::new(Nucleo {
                cerrada: false,
                catalogo: Catalogo::incluido()?,
                datos: Datos::incluidos()?,
                sesion: None,
            }),
            cerrando: AtomicBool::new(false),
        })
    }
    pub fn iniciar_cierre(&self) -> bool {
        !self.cerrando.swap(true, Ordering::SeqCst)
    }
    pub fn cerrando(&self) -> bool {
        self.cerrando.load(Ordering::SeqCst)
    }
    pub async fn bloquear(&self) -> MutexGuard<'_, Nucleo> {
        self.nucleo.lock().await
    }
}

pub fn emitir(app: &AppHandle, p: &ActualizacionViva) -> Result<(), String> {
    app.emit("aguila://actualizacion", p)
        .map_err(|e| format!("decisión/avance aplicado; no se pudo notificar: {e}; recarga estado"))
}
