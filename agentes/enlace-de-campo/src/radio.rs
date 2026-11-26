//! Radio simulada: envio de ordenes con perdida, latencia, acuse y reintentos.
use lima_contratos::doctrina::Enlace;
use lima_contratos::{Evento, IncidenteId, PlanId, UnidadId};
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};

/// Semilla fija de la radio. Con la misma semilla se pierden siempre los mismos mensajes.
pub const SEMILLA_RADIO: u64 = 42;

/// Una orden se identifica por la unidad que la recibe y el incidente al que va.
type Clave = (UnidadId, IncidenteId);

/// Una orden que se esta transmitiendo a una unidad.
#[derive(Clone, Serialize, Deserialize)]
struct Orden {
    /// Envios hechos hasta ahora (el primero cuenta).
    intentos: u8,
    /// Instante del ultimo envio.
    enviado_s: f64,
    /// Instante en que llega el acuse; None si este envio se perdio.
    acuse_s: Option<f64>,
    /// Cuantos numeros al azar consumio ya esta orden.
    sorteos: u64,
}

/// La radio: ordenes en curso, las que esperan un plan y las ya confirmadas. Todo ordenado para ser repetible.
#[derive(Default)]
pub struct Radio {
    /// Ordenes transmitidas que aun no se cerraron.
    en_curso: BTreeMap<Clave, Orden>,
    /// Asignaciones de un plan que todavia no fue aprobado.
    en_espera: BTreeMap<PlanId, Vec<Clave>>,
    /// Planes ya aprobados: sus asignaciones se transmiten sin esperar.
    aprobados: BTreeSet<PlanId>,
    /// Ordenes que la unidad ya confirmo: no se vuelven a transmitir aunque se repita la asignacion.
    confirmadas: BTreeSet<Clave>,
}

/// El estado de la radio en una forma que se puede guardar y volver a cargar.
#[derive(Default, Serialize, Deserialize)]
pub struct MemoriaRadio {
    /// Ordenes en curso.
    en_curso: Vec<(Clave, Orden)>,
    /// Asignaciones que esperan la aprobacion de su plan.
    en_espera: Vec<(PlanId, Vec<Clave>)>,
    /// Planes aprobados.
    aprobados: Vec<PlanId>,
    /// Ordenes ya confirmadas por la unidad.
    confirmadas: Vec<Clave>,
}

// Operaciones de la radio: guardar, recuperar, recibir asignaciones y planes, y revisar en cada tick.
impl Radio {
    /// Copia el estado de la radio a una forma que se puede guardar.
    pub fn guardar(&self) -> MemoriaRadio {
        MemoriaRadio {
            en_curso: self.en_curso.iter().map(|(c, o)| (c.clone(), o.clone())).collect(),
            en_espera: self.en_espera.iter().map(|(p, c)| (*p, c.clone())).collect(),
            aprobados: self.aprobados.iter().copied().collect(),
            confirmadas: self.confirmadas.iter().cloned().collect(),
        }
    }

    /// Reconstruye la radio a partir del estado guardado.
    pub fn restaurar(memoria: MemoriaRadio) -> Self {
        Self {
            en_curso: memoria.en_curso.into_iter().collect(),
            en_espera: memoria.en_espera.into_iter().collect(),
            aprobados: memoria.aprobados.into_iter().collect(),
            confirmadas: memoria.confirmadas.into_iter().collect(),
        }
    }

    /// Llega una asignacion. Si pertenece a un plan sin aprobar, espera; si no, se transmite ya.
    pub fn asignar(&mut self, clave: Clave, plan: Option<PlanId>, t: f64, enlace: &Enlace) {
        match plan {
            Some(plan_id) if !self.aprobados.contains(&plan_id) => {
                self.en_espera.entry(plan_id).or_default().push(clave);
            }
            _ => self.enviar(clave, t, enlace),
        }
    }

    /// Se aprueba un plan: se transmiten las asignaciones que lo esperaban.
    pub fn aprobar(&mut self, plan_id: PlanId, t: f64, enlace: &Enlace) {
        self.aprobados.insert(plan_id);
        for clave in self.en_espera.remove(&plan_id).unwrap_or_default() {
            self.enviar(clave, t, enlace);
        }
    }

    /// Abre una orden nueva y hace su primer envio, salvo que ya este en curso o confirmada.
    fn enviar(&mut self, clave: Clave, t: f64, enlace: &Enlace) {
        // Una orden en curso no se duplica y una ya confirmada no se repite.
        if self.en_curso.contains_key(&clave) || self.confirmadas.contains(&clave) {
            return;
        }
        let mut orden = Orden { intentos: 0, enviado_s: t, acuse_s: None, sorteos: 0 };
        transmitir(&clave, &mut orden, t, enlace);
        self.en_curso.insert(clave, orden);
    }

    /// En cada tick: confirma las ordenes con acuse, reintenta las vencidas y cierra las agotadas.
    pub fn revisar(&mut self, ahora_s: f64, enlace: &Enlace) -> Vec<Evento> {
        let mut eventos = Vec::new();
        let mut cerradas = Vec::new();
        for (clave, orden) in self.en_curso.iter_mut() {
            let (unidad, incidente) = (clave.0.clone(), clave.1.clone());
            match orden.acuse_s {
                Some(acuse_s) if ahora_s >= acuse_s => {
                    eventos.push(Evento::OrdenConfirmada { unidad, incidente, intentos: orden.intentos });
                    self.confirmadas.insert(clave.clone());
                    cerradas.push(clave.clone());
                }
                Some(_) => {}
                None if ahora_s < orden.enviado_s + enlace.confirmacion_max_s => {}
                // Ya se hizo el envio inicial mas todos los reintentos permitidos.
                None if orden.intentos > enlace.reintentos_max => {
                    eventos.push(Evento::OrdenSinRespuesta { unidad, incidente, intentos: orden.intentos });
                    cerradas.push(clave.clone());
                }
                None => transmitir(clave, orden, ahora_s, enlace),
            }
        }
        for clave in cerradas {
            self.en_curso.remove(&clave);
        }
        eventos
    }
}

/// Un envio por radio: se sortea si se pierde y, si llega, cuanto tarda el acuse.
fn transmitir(clave: &Clave, orden: &mut Orden, t: f64, enlace: &Enlace) {
    orden.intentos = orden.intentos.saturating_add(1);
    orden.enviado_s = t;
    let se_pierde = sorteo(clave, &mut orden.sorteos) < f64::from(enlace.perdida_radio);
    orden.acuse_s = if se_pierde {
        None
    } else {
        // Latencia del acuse: entre 0 y la mitad de la espera maxima.
        Some(t + sorteo(clave, &mut orden.sorteos) * enlace.confirmacion_max_s / 2.0)
    };
}

/// Numero en [0, 1) que depende solo de la semilla, la orden y cuantos sorteos lleva.
fn sorteo(clave: &Clave, sorteos: &mut u64) -> f64 {
    let base = SEMILLA_RADIO ^ huella(&clave.0 .0) ^ huella(&clave.1 .0).rotate_left(32);
    *sorteos += 1;
    let mut x = base.wrapping_add(sorteos.wrapping_mul(0x9E37_79B9_7F4A_7C15));
    // Mezcla SplitMix64.
    x = (x ^ (x >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
    x = (x ^ (x >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
    x ^= x >> 31;
    (x >> 11) as f64 / (1u64 << 53) as f64
}

/// Huella FNV-1a de un texto: igual en toda maquina y en toda corrida.
fn huella(texto: &str) -> u64 {
    texto.bytes().fold(0xCBF2_9CE4_8422_2325, |h, b| (h ^ u64::from(b)).wrapping_mul(0x0000_0100_0000_01B3))
}
