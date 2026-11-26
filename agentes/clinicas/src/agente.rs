//! E9 como `Agente`: solo traduce eventos a llamadas de `atencion.rs`. Sin tokio.
use crate::atencion::Estado;
use crate::politica::Politica;
use crate::recuperacion::Instantanea;
use crate::red::RedDeClinicas;
use crate::reservas::Paciente;
use crate::salida::Salida;
use lima_contratos::{Agente, AgenteId, ClinicaId, Contexto, Evento, Libres, MapaDeLima, Mensaje};
use tracing::{debug, error};

/// El agente de E9. Administra todas las clínicas del mapa (o las que diga la configuración).
#[derive(Debug, Clone, Default)]
pub struct Clinicas {
    config: Vec<(ClinicaId, Libres)>,
    politica: Politica,
    estado: Option<Estado>,
    pendiente: Option<Instantanea>,
}

impl Clinicas {
    /// Fija las camas de algunas clínicas (como `clinicas` de un escenario); el resto sale del mapa.
    pub fn con_camas(config: Vec<(ClinicaId, Libres)>) -> Self {
        Self { config, ..Self::default() }
    }

    pub fn con_politica(mut self, politica: Politica) -> Self {
        self.politica = politica;
        self
    }

    /// Vuelve después de una caída con el estado guardado.
    pub fn restaurada(instantanea: Instantanea) -> Self {
        Self { pendiente: Some(instantanea), ..Self::default() }
    }

    /// Todo el estado en datos simples, para guardarlo (Hito 5). `None` si aún no arrancó.
    pub fn instantanea(&self) -> Option<Instantanea> {
        self.estado.as_ref().map(Instantanea::de)
    }

    pub fn estado(&self) -> Option<&Estado> {
        self.estado.as_ref()
    }

    /// Arranca la red la primera vez (y anuncia todas las clínicas).
    fn preparar(&mut self, mapa: &MapaDeLima, s: &mut Salida) -> Option<&mut Estado> {
        if self.estado.is_none() {
            let estado = match self.pendiente.take() {
                Some(i) => i.restaurar(mapa),
                None => RedDeClinicas::con_camas(mapa, &self.config).map(|red| Estado::nuevo(red, self.politica)),
            };
            match estado {
                Ok(e) => {
                    s.todas(&e.red);
                    self.estado = Some(e);
                }
                Err(error) => error!(%error, "E9 no pudo arrancar la red de clínicas"),
            }
        }
        self.estado.as_mut()
    }
}

impl Agente for Clinicas {
    fn id(&self) -> AgenteId {
        AgenteId::nuevo("clinicas")
    }

    fn escucha(&self, evento: &Evento) -> bool {
        matches!(evento, Evento::UnidadAsignada { .. } | Evento::UnidadEn { .. } | Evento::ReservaSolicitud { .. })
    }

    fn manejar(&mut self, entrada: &Mensaje, ctx: &Contexto) -> Vec<Evento> {
        let mut s = Salida::default();
        let Some(estado) = self.preparar(ctx.mapa, &mut s) else { return Vec::new() };
        match &entrada.evento {
            Evento::UnidadAsignada { unidad, destino, .. } => estado.unidades.asignada(unidad, destino.as_ref()),
            Evento::UnidadEn { unidad, nodo, restante_m } => {
                estado.llegada(unidad, *nodo, *restante_m, ctx.ahora_s, &mut s)
            }
            Evento::ReservaSolicitud { unidad, incidente, especialidad, riesgo_vital } => {
                let p = Paciente { incidente: incidente.clone(), unidad: unidad.clone() };
                let decision = estado.atender(p, *especialidad, *riesgo_vital, ctx.ahora_s, &mut s);
                debug!(?decision, t = ctx.ahora_s, "pedido atendido");
            }
            _ => {}
        }
        s.cerrar(&estado.red)
    }

    fn al_tick(&mut self, ctx: &Contexto) -> Vec<Evento> {
        let mut s = Salida::default();
        let Some(estado) = self.preparar(ctx.mapa, &mut s) else { return Vec::new() };
        estado.liberar_terminadas(ctx.ahora_s, &mut s);
        s.cerrar(&estado.red)
    }
}
