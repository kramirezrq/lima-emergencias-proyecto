//! E3 · Infraestructura. Ver docs/agentes/E3-infraestructura.md
//!
//! Dueño del estado de las calles: convierte cada `OrdenCierre` en `CalleCerrada`, reabre sola
//! la calle cuando vence la duración (`CalleReabierta`) y mantiene los pesos de la red vial.
use lima_contratos::{Agente, AgenteId, AristaId, Contexto, Emisor, Evento, MapaDeLima, Mensaje};

mod auditoria;
mod aviso;
mod calle;
mod circulacion;
mod error;
mod recuperacion;
mod red_vial;
mod replica;

pub use auditoria::auditar;
pub use aviso::calidad_del_aviso;
pub use calle::{Calle, CausaDePeso, Cierre};
pub use circulacion::exceptuada;
pub use error::ErrorDeCalles;
pub use red_vial::{EstadoDeCalle, Novedad, RedVial};

#[derive(Default)]
pub struct Infraestructura {
    /// Se arma con el mapa del contexto la primera vez que hace falta.
    red: Option<RedVial>,
    /// `CalleCerrada` de órdenes reejecutadas al recuperarse del log; salen en el próximo tick.
    por_publicar: Vec<Evento>,
}

/// `None` es un cierre indefinido; una duración que no sea finita y positiva se rechaza.
pub(crate) fn vencimiento(duracion_s: Option<f64>, ahora_s: f64) -> Result<Option<f64>, ErrorDeCalles> {
    match duracion_s {
        None => Ok(None),
        Some(d) if d.is_finite() && d > 0.0 => Ok(Some(ahora_s + d)),
        Some(d) => Err(ErrorDeCalles::DuracionInvalida(d)),
    }
}

impl Infraestructura {
    /// Agente que arranca con una red ya armada (por ejemplo, recuperada del log).
    pub(crate) fn con_red(red: RedVial, por_publicar: Vec<Evento>) -> Self {
        Self { red: Some(red), por_publicar }
    }

    /// La red vial, si ya se armó (para consultas, réplicas y pruebas).
    pub fn red(&self) -> Option<&RedVial> {
        self.red.as_ref()
    }

    /// La red vial, armándola con `mapa` si aún no existe.
    pub fn red_de(&mut self, mapa: &MapaDeLima) -> &mut RedVial {
        self.red.get_or_insert_with(|| RedVial::desde_mapa(mapa))
    }

    fn ordenar_cierre(
        &mut self,
        arista: AristaId,
        motivo: &str,
        duracion_s: Option<f64>,
        emisor: Emisor,
        ctx: &Contexto,
    ) -> Result<Option<Evento>, ErrorDeCalles> {
        let vence_s = vencimiento(duracion_s, ctx.ahora_s)?;
        let cierre = Cierre { emisor: Some(emisor), motivo: motivo.to_string(), vence_s };
        if self.red_de(ctx.mapa).cerrar(arista, cierre)? == Novedad::Prorrogada {
            tracing::info!(
                t = ctx.ahora_s,
                arista = arista.0,
                ?emisor,
                "orden sobre calle ya cerrada: no se repite CalleCerrada"
            );
            return Ok(None);
        }
        let (latencia_s, confiabilidad) = calidad_del_aviso(emisor);
        tracing::info!(
            t = ctx.ahora_s,
            arista = arista.0,
            motivo,
            ?vence_s,
            "calle marcada como cerrada: publica CalleCerrada"
        );
        Ok(Some(Evento::CalleCerrada { arista, motivo: motivo.to_string(), emisor, latencia_s, confiabilidad }))
    }
}

impl Agente for Infraestructura {
    fn id(&self) -> AgenteId {
        AgenteId::nuevo("infraestructura")
    }

    fn escucha(&self, evento: &Evento) -> bool {
        matches!(evento, Evento::IncidenteReportado { .. } | Evento::OrdenCierre { .. })
    }

    fn manejar(&mut self, entrada: &Mensaje, ctx: &Contexto) -> Vec<Evento> {
        match &entrada.evento {
            Evento::OrdenCierre { arista, motivo, duracion_s, emisor } => {
                tracing::info!(t = ctx.ahora_s, arista = arista.0, ?emisor, ?duracion_s, "recibe OrdenCierre");
                match self.ordenar_cierre(*arista, motivo, *duracion_s, *emisor, ctx) {
                    Ok(evento) => evento.into_iter().collect(),
                    Err(error) => {
                        tracing::warn!(arista = arista.0, %error, "orden de cierre rechazada");
                        Vec::new()
                    }
                }
            }
            Evento::IncidenteReportado { incidente } => {
                // Los contratos no traen un evento de cambio de peso: el incidente solo se anota.
                tracing::debug!(incidente = %incidente.id, nodo = incidente.nodo.0, "incidente anotado; no cambia pesos");
                Vec::new()
            }
            _ => Vec::new(),
        }
    }

    /// Publica los cierres reejecutados tras una recuperación y reabre las calles cuya duración venció.
    fn al_tick(&mut self, ctx: &Contexto) -> Vec<Evento> {
        let mut eventos = std::mem::take(&mut self.por_publicar);
        let Some(red) = self.red.as_mut() else { return eventos };
        for arista in red.vencidas(ctx.ahora_s) {
            if red.reabrir(arista).is_err() {
                continue;
            }
            tracing::info!(t = ctx.ahora_s, arista = arista.0, "vence el cierre: publica CalleReabierta");
            eventos.push(Evento::CalleReabierta { arista });
        }
        eventos
    }
}

#[cfg(test)]
mod pruebas {
    use super::*;

    fn evento(json: &str) -> Evento {
        serde_json::from_str(json).expect("evento de ejemplo válido")
    }

    #[test]
    fn escucha_lo_que_dice_su_documento() {
        let agente = Infraestructura::default();
        for json in [
            r#"{"ev":"IncidenteReportado","id":"INC-1","tipo":"robo","nodo":1,"distrito":"Surco","gravedad":3,"nivel_emergencia":1}"#,
            r#"{"ev":"OrdenCierre","arista":1,"motivo":"x","emisor":"MML"}"#,
        ] {
            assert!(agente.escucha(&evento(json)), "debe escuchar {json}");
        }
        assert!(!agente.escucha(&evento(r#"{"ev":"LlamadaDescartada","motivo":"falsa"}"#)));
    }
}
