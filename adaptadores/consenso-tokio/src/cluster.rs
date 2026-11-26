//! El cliente de las réplicas concurrentes: arranca las tareas, propone comandos y
//! espera a que la mayoría los confirme. Misma interfaz que el `Cluster` paso a paso.
use crate::enrutador::{Control, Enrutador};
use crate::replica::{Lideres, Orden, Replica, Vista, PASO};
use agente_consenso::log::Entrada;
use agente_consenso::nodo::NodoRaft;
use agente_consenso::rpc::Azar;
use agente_consenso::{Comando, ConfigRaft, Confirmacion, ErrorDeConsenso, Rol};
use std::collections::{BTreeMap, BTreeSet};
use std::time::Duration;
use tokio::sync::{mpsc, oneshot, watch};
use tokio::task::JoinHandle;
use tokio::time::{sleep, Instant};

/// Si en este plazo el comando no se confirma, se reintenta con el líder que haya.
const REINTENTO: Duration = Duration::from_millis(500);

pub struct ClusterTokio {
    ordenes: Vec<mpsc::UnboundedSender<Orden>>,
    control: mpsc::UnboundedSender<Control>,
    vistas: Vec<watch::Receiver<Vista>>,
    lideres: Lideres,
    tareas: Vec<JoinHandle<()>>,
}

impl ClusterTokio {
    /// Arranca `total` réplicas y el enrutador. Se llama dentro de un runtime de tokio.
    pub fn arrancar(total: usize, semilla: u64, config: ConfigRaft) -> Self {
        let (salida, sobres) = mpsc::unbounded_channel();
        let (control, control_rx) = mpsc::unbounded_channel();
        let lideres = Lideres::default();
        let (mut ordenes, mut vistas, mut tareas) = (Vec::new(), Vec::new(), Vec::new());
        for id in 0..total {
            let mut azar = Azar::con_semilla(semilla.wrapping_mul(31).wrapping_add(id as u64 + 1));
            let nodo = NodoRaft::nuevo(id, total, config, &mut azar);
            let (orden_tx, buzon) = mpsc::unbounded_channel();
            let (vista, vista_rx) = watch::channel(Replica::vista_de(&nodo, true));
            let replica = Replica {
                nodo,
                azar,
                buzon,
                salida: salida.clone(),
                vista,
                lideres: lideres.clone(),
            };
            tareas.push(tokio::spawn(replica.correr()));
            ordenes.push(orden_tx);
            vistas.push(vista_rx);
        }
        let enrutador = Enrutador {
            sobres,
            control: control_rx,
            replicas: ordenes.clone(),
        };
        tareas.push(tokio::spawn(enrutador.correr()));
        Self {
            ordenes,
            control,
            vistas,
            lideres,
            tareas,
        }
    }

    pub fn vistas(&self) -> Vec<Vista> {
        self.vistas.iter().map(|v| v.borrow().clone()).collect()
    }

    /// Líder vivo del término más alto.
    pub fn lider(&self) -> Option<usize> {
        let vistas = self.vistas();
        vistas
            .iter()
            .filter(|v| v.viva && v.rol == Rol::Lider)
            .max_by_key(|v| v.termino)
            .map(|v| v.id)
    }

    pub async fn esperar_lider(&self, plazo: Duration) -> Option<usize> {
        let limite = Instant::now() + plazo;
        while Instant::now() < limite {
            if let Some(lider) = self.lider() {
                return Some(lider);
            }
            sleep(PASO).await;
        }
        None
    }

    pub fn tumbar(&self, id: usize) {
        let _ = self.control.send(Control::Caer(id));
    }
    pub fn levantar(&self, id: usize) {
        let _ = self.control.send(Control::Levantar(id));
    }
    pub fn particionar(&self, grupos: Vec<Vec<usize>>) {
        let _ = self.control.send(Control::Particionar(grupos));
    }
    pub fn sanar(&self) {
        let _ = self.control.send(Control::Sanar);
    }

    pub fn tumbar_lider(&self) -> Option<usize> {
        let lider = self.lider()?;
        self.tumbar(lider);
        Some(lider)
    }

    /// El log confirmado de la réplica que más ha confirmado.
    pub fn log_confirmado(&self) -> Vec<Entrada> {
        self.vistas()
            .into_iter()
            .max_by_key(|v| v.confirmado)
            .map(|v| v.log_confirmado)
            .unwrap_or_default()
    }

    pub fn lideres_por_termino(&self) -> BTreeMap<u64, BTreeSet<usize>> {
        self.lideres
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .clone()
    }

    fn esta_confirmada(&self, c: Confirmacion) -> bool {
        self.vistas().iter().any(|v| {
            v.log_confirmado
                .get(c.indice - 1)
                .is_some_and(|e| e.termino == c.termino)
        })
    }

    /// Entrega el comando al líder y espera a que la mayoría lo confirme.
    pub async fn proponer(
        &self,
        comando: Comando,
        plazo: Duration,
    ) -> Result<Confirmacion, ErrorDeConsenso> {
        let limite = Instant::now() + plazo;
        while Instant::now() < limite {
            let Some(lider) = self.lider() else {
                sleep(PASO).await;
                continue;
            };
            let (respuesta, recibida) = oneshot::channel();
            if self.ordenes[lider]
                .send(Orden::Proponer(comando.clone(), respuesta))
                .is_err()
            {
                break;
            }
            let Ok(Some(propuesta)) = recibida.await else {
                sleep(PASO).await;
                continue;
            };
            if self
                .esperar(propuesta, limite.min(Instant::now() + REINTENTO))
                .await
            {
                return Ok(propuesta);
            }
        }
        Err(ErrorDeConsenso::SinMayoria(plazo.as_millis() as u64))
    }

    async fn esperar(&self, propuesta: Confirmacion, hasta: Instant) -> bool {
        while Instant::now() < hasta {
            if self.esta_confirmada(propuesta) {
                return true;
            }
            sleep(PASO).await;
        }
        self.esta_confirmada(propuesta)
    }

    /// Cierra los canales y espera a que terminen todas las tareas.
    pub async fn apagar(self) {
        drop(self.ordenes);
        drop(self.control);
        for tarea in self.tareas {
            let _ = tarea.await;
        }
    }
}
