//! La red entre réplicas como tarea: recibe cada RPC y lo entrega solo si las dos
//! réplicas están vivas y del mismo lado de la partición. Reusa la `Red` del agente.
use crate::replica::Orden;
use agente_consenso::red::Red;
use agente_consenso::rpc::Sobre;
use tokio::sync::mpsc;

/// Fallas que el cliente o las pruebas inyectan.
#[derive(Debug, Clone, PartialEq)]
pub enum Control {
    Caer(usize),
    Levantar(usize),
    Particionar(Vec<Vec<usize>>),
    Sanar,
}

pub struct Enrutador {
    pub sobres: mpsc::UnboundedReceiver<Sobre>,
    pub control: mpsc::UnboundedReceiver<Control>,
    pub replicas: Vec<mpsc::UnboundedSender<Orden>>,
}

impl Enrutador {
    /// Termina cuando ya nadie puede mandarle sobres ni órdenes.
    pub async fn correr(mut self) {
        let mut red = Red::nueva(self.replicas.len());
        loop {
            tokio::select! {
                sobre = self.sobres.recv() => {
                    let Some(sobre) = sobre else { return };
                    if !red.conectadas(sobre.de, sobre.para) { continue; }
                    let _ = self.replicas[sobre.para].send(Orden::Rpc(sobre));
                }
                orden = self.control.recv() => {
                    let Some(orden) = orden else { return };
                    self.aplicar(&mut red, orden);
                }
            }
        }
    }

    fn aplicar(&self, red: &mut Red, control: Control) {
        match control {
            Control::Caer(id) => {
                red.tumbar(id);
                let _ = self.replicas[id].send(Orden::Caer);
            }
            Control::Levantar(id) => {
                red.levantar(id);
                let _ = self.replicas[id].send(Orden::Levantar);
            }
            Control::Particionar(grupos) => red.particionar(&grupos),
            Control::Sanar => red.sanar(),
        }
    }
}
