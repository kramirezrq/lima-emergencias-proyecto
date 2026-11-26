//! Recuperar Infraestructura desde el log replicado (Hito 5), por ejemplo cuando cae la central y
//! otra réplica toma su lugar.
//!
//! `CalleCerrada` no trae la duración del cierre, así que con solo `CalleCerrada` y
//! `CalleReabierta` una réplica sabe qué calles están cerradas pero no cuándo reabrirlas. Por eso el
//! log debe incluir también cada `OrdenCierre`, con su `t`: de ahí sale el vencimiento. Se aplican
//! las mismas reglas que el agente en vivo:
//! - una orden con duración inválida o sobre una arista inexistente se descarta;
//! - una orden sobre una calle abierta queda a la espera de su `CalleCerrada`;
//! - una orden sobre una calle cerrada prorroga el cierre.
use crate::calle::Cierre;
use crate::error::ErrorDeCalles;
use crate::red_vial::RedVial;
use crate::{calidad_del_aviso, vencimiento, Infraestructura};
use lima_contratos::{AristaId, Evento, MapaDeLima, Mensaje};
use std::collections::BTreeMap;

/// Un evento del log que no cambia la red (arista inexistente, reapertura repetida) se registra y se salta.
fn anotar(resultado: Result<(), ErrorDeCalles>, arista: AristaId) {
    if let Err(error) = resultado {
        tracing::debug!(arista = arista.0, %error, "evento del log que no cambia la red: se salta");
    }
}

/// Red reconstruida y órdenes aceptadas cuyo `CalleCerrada` no alcanzó a entrar al log.
fn reconstruir(mapa: &MapaDeLima, registro: &[Mensaje]) -> (RedVial, BTreeMap<AristaId, Cierre>) {
    let mut red = RedVial::desde_mapa(mapa);
    let mut pendientes: BTreeMap<AristaId, Cierre> = BTreeMap::new();
    for mensaje in registro {
        match &mensaje.evento {
            Evento::OrdenCierre { arista, motivo, duracion_s, emisor } => {
                let Ok(vence_s) = vencimiento(*duracion_s, mensaje.t) else { continue };
                let cierre = Cierre { emisor: Some(*emisor), motivo: motivo.clone(), vence_s };
                if red.calle(*arista).is_err() {
                    continue;
                }
                if red.esta_cerrada(*arista) {
                    anotar(red.cerrar(*arista, cierre).map(|_| ()), *arista); // prórroga
                } else {
                    pendientes.insert(*arista, cierre);
                }
            }
            Evento::CalleCerrada { arista, motivo, emisor, .. } => {
                let vence_s = pendientes.remove(arista).and_then(|c| c.vence_s);
                let cierre = Cierre { emisor: Some(*emisor), motivo: motivo.clone(), vence_s };
                anotar(red.cerrar(*arista, cierre).map(|_| ()), *arista);
            }
            Evento::CalleReabierta { arista } => anotar(red.reabrir(*arista), *arista),
            _ => {}
        }
    }
    (red, pendientes)
}

impl RedVial {
    /// Estado de las calles según un log en orden causal. Un `CalleCerrada` sin su `OrdenCierre`
    /// queda como cierre indefinido.
    pub fn desde_registro(mapa: &MapaDeLima, registro: &[Mensaje]) -> Self {
        reconstruir(mapa, registro).0
    }
}

impl Infraestructura {
    /// Agente que continúa donde quedó el del registro: mismas calles cerradas y mismos
    /// vencimientos, así que reabre a la misma hora y no repite ningún `CalleCerrada`.
    ///
    /// Si el log se cortó entre una `OrdenCierre` aceptada y su `CalleCerrada` (cayó la central en
    /// ese instante), la orden se vuelve a ejecutar y su `CalleCerrada` sale en el primer tick.
    pub fn recuperar(mapa: &MapaDeLima, registro: &[Mensaje]) -> Self {
        let (mut red, pendientes) = reconstruir(mapa, registro);
        let mut por_publicar = Vec::new();
        for (arista, cierre) in pendientes {
            let (Some(emisor), motivo) = (cierre.emisor, cierre.motivo.clone()) else { continue };
            if red.cerrar(arista, cierre).is_err() {
                continue;
            }
            let (latencia_s, confiabilidad) = calidad_del_aviso(emisor);
            por_publicar.push(Evento::CalleCerrada { arista, motivo, emisor, latencia_s, confiabilidad });
        }
        let (cerradas, reejecutadas) = (red.cerradas().len(), por_publicar.len());
        tracing::info!(cerradas, reejecutadas, mensajes = registro.len(), "infraestructura recuperada del log");
        Self::con_red(red, por_publicar)
    }
}
