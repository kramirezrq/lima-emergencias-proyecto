//! Réplicas del estado de las calles (Hito 5). El estado se deriva del log de eventos: una
//! réplica que aplica los mismos `CalleCerrada` y `CalleReabierta` queda igual que la original.
//! Replicar el log es trabajo de E7; aquí solo se garantiza que aplicarlo es determinista e
//! idempotente (un evento repetido no cambia nada).
use crate::calle::Cierre;
use crate::error::ErrorDeCalles;
use crate::red_vial::RedVial;
use lima_contratos::Evento;

impl RedVial {
    /// Aplica un evento ya confirmado del log. Los eventos que no son de calles se ignoran.
    pub fn aplicar(&mut self, evento: &Evento) -> Result<(), ErrorDeCalles> {
        match evento {
            Evento::CalleCerrada { arista, motivo, emisor, .. } => {
                let cierre = Cierre { emisor: Some(*emisor), motivo: motivo.clone(), vence_s: None };
                self.cerrar(*arista, cierre).map(|_| ())
            }
            Evento::CalleReabierta { arista } => match self.reabrir(*arista) {
                Err(ErrorDeCalles::NoEstabaCerrada(_)) => Ok(()),
                otro => otro,
            },
            _ => Ok(()),
        }
    }
}
