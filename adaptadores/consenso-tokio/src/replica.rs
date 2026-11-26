//! Una réplica de Raft como tarea de tokio. La lógica es la misma `NodoRaft` del agente;
//! aquí solo cambia quién la mueve: un temporizador y un buzón en vez del paso a paso.
use agente_consenso::log::Entrada;
use agente_consenso::nodo::NodoRaft;
use agente_consenso::rpc::{Azar, Sobre};
use agente_consenso::{Comando, Confirmacion, Rol};
use std::collections::{BTreeMap, BTreeSet};
use std::sync::{Arc, Mutex};
use std::time::Duration;
use tokio::sync::{mpsc, oneshot, watch};
use tokio::time::{interval, MissedTickBehavior};

/// Cada cuánto avanza el reloj de la réplica (igual que `PASO_MS` del simulador).
pub const PASO: Duration = Duration::from_millis(10);

/// Lo que llega al buzón de una réplica.
pub enum Orden {
    Rpc(Sobre),
    Proponer(Comando, oneshot::Sender<Option<Confirmacion>>),
    Caer,
    Levantar,
}

/// Foto del estado de una réplica, para que el cliente y las pruebas la observen.
#[derive(Debug, Clone, PartialEq)]
pub struct Vista {
    pub id: usize,
    pub viva: bool,
    pub rol: Rol,
    pub termino: u64,
    pub confirmado: usize,
    pub log_confirmado: Vec<Entrada>,
}

pub type Lideres = Arc<Mutex<BTreeMap<u64, BTreeSet<usize>>>>;

pub struct Replica {
    pub nodo: NodoRaft,
    pub azar: Azar,
    pub buzon: mpsc::UnboundedReceiver<Orden>,
    pub salida: mpsc::UnboundedSender<Sobre>,
    pub vista: watch::Sender<Vista>,
    pub lideres: Lideres,
}

impl Replica {
    pub fn vista_de(nodo: &NodoRaft, viva: bool) -> Vista {
        Vista {
            id: nodo.id,
            viva,
            rol: nodo.rol,
            termino: nodo.termino,
            confirmado: nodo.confirmado,
            log_confirmado: nodo.log.rango(1, nodo.confirmado),
        }
    }

    /// Bucle de la tarea: termina cuando se cierra el buzón o la red.
    pub async fn correr(mut self) {
        let mut reloj = interval(PASO);
        reloj.set_missed_tick_behavior(MissedTickBehavior::Delay);
        let mut viva = true;
        loop {
            let sobres = tokio::select! {
                _ = reloj.tick(), if viva => self.nodo.tick(PASO.as_millis() as u64, &mut self.azar),
                orden = self.buzon.recv() => {
                    let Some(orden) = orden else { return };
                    self.atender(orden, &mut viva)
                }
            };
            for sobre in sobres {
                if self.salida.send(sobre).is_err() {
                    return;
                }
            }
            self.publicar(viva);
        }
    }

    fn atender(&mut self, orden: Orden, viva: &mut bool) -> Vec<Sobre> {
        match orden {
            Orden::Rpc(sobre) if *viva => self.nodo.recibir(sobre, &mut self.azar),
            Orden::Rpc(_) => Vec::new(),
            Orden::Proponer(comando, respuesta) => {
                let termino = self.nodo.termino;
                let hecho = if *viva {
                    self.nodo.proponer(comando)
                } else {
                    None
                };
                let _ = respuesta.send(hecho.map(|indice| Confirmacion { indice, termino }));
                if hecho.is_some() {
                    self.nodo.replicar_a_todos()
                } else {
                    Vec::new()
                }
            }
            Orden::Caer => {
                *viva = false;
                Vec::new()
            }
            Orden::Levantar => {
                *viva = true;
                self.nodo.reanudar(&mut self.azar);
                Vec::new()
            }
        }
    }

    /// Publica la vista solo si cambió algo que importa, y anota al líder de este término.
    fn publicar(&self, viva: bool) {
        if viva && self.nodo.es_lider() {
            let mut lideres = self.lideres.lock().unwrap_or_else(|e| e.into_inner());
            lideres
                .entry(self.nodo.termino)
                .or_default()
                .insert(self.nodo.id);
        }
        let nodo = &self.nodo;
        self.vista.send_if_modified(|v| {
            let igual = v.viva == viva
                && v.rol == nodo.rol
                && v.termino == nodo.termino
                && v.confirmado == nodo.confirmado;
            if !igual {
                *v = Self::vista_de(nodo, viva);
            }
            !igual
        });
    }
}
