//! Vigilancia del silencio de GPS: una ficha por unidad.
use lima_contratos::{Evento, NodoId, UnidadId};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

/// Estado de una unidad en campo.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
enum Estado {
    /// Reporta posicion con normalidad.
    Conectada,
    /// Paso el silencio maximo sin reportar: ya se aviso.
    SinSenal,
    /// Se averio: no se vigila mas.
    Averiada,
}

/// Lo que se sabe de una unidad: su estado y su ultimo reporte de posicion.
#[derive(Debug, Clone, Serialize, Deserialize)]
struct Ficha {
    /// Estado actual de la unidad.
    estado: Estado,
    /// Instante, en segundos de simulacion, del ultimo reporte de posicion.
    ultimo_ping_s: f64,
    /// Ultimo punto del mapa donde se la vio.
    ultimo_nodo: NodoId,
}

/// Fichas ordenadas por unidad: los avisos de un mismo tick salen siempre en el mismo orden.
#[derive(Default)]
pub struct VigiaGps {
    /// Una ficha por unidad, ordenadas por identificador.
    fichas: BTreeMap<UnidadId, Ficha>,
}

/// Las fichas en una forma que se puede guardar y volver a cargar.
#[derive(Default, Serialize, Deserialize)]
pub struct MemoriaGps(Vec<(UnidadId, Ficha)>);

// Operaciones del vigia: guardar, recuperar, recibir un ping, registrar una averia y revisar silencios.
impl VigiaGps {
    /// Copia las fichas a una forma que se puede guardar.
    pub fn guardar(&self) -> MemoriaGps {
        MemoriaGps(self.fichas.iter().map(|(u, f)| (u.clone(), f.clone())).collect())
    }

    /// Reconstruye el vigia a partir de las fichas guardadas.
    pub fn restaurar(memoria: MemoriaGps) -> Self {
        Self { fichas: memoria.0.into_iter().collect() }
    }

    /// Llega un reporte de posicion. Devuelve SenalRecuperada si la unidad estaba en silencio.
    pub fn ping(&mut self, unidad: &UnidadId, nodo: NodoId, t: f64) -> Option<Evento> {
        match self.fichas.get_mut(unidad) {
            // Una unidad averiada no se vigila: su ping no la devuelve a Conectada.
            Some(ficha) if ficha.estado == Estado::Averiada => {
                ficha.ultimo_nodo = nodo;
                None
            }
            Some(ficha) => {
                let estaba_en_silencio = ficha.estado == Estado::SinSenal;
                ficha.estado = Estado::Conectada;
                ficha.ultimo_ping_s = t;
                ficha.ultimo_nodo = nodo;
                estaba_en_silencio.then(|| Evento::SenalRecuperada { unidad: unidad.clone(), nodo })
            }
            None => {
                let ficha = Ficha { estado: Estado::Conectada, ultimo_ping_s: t, ultimo_nodo: nodo };
                self.fichas.insert(unidad.clone(), ficha);
                None
            }
        }
    }

    /// La unidad se averio: deja de vigilarse.
    pub fn averia(&mut self, unidad: &UnidadId, t: f64) {
        self.fichas
            .entry(unidad.clone())
            .and_modify(|ficha| ficha.estado = Estado::Averiada)
            .or_insert(Ficha { estado: Estado::Averiada, ultimo_ping_s: t, ultimo_nodo: NodoId(0) });
    }

    /// En cada tick: toda unidad Conectada con mas de silencio_max_s sin ping pasa a SinSenal.
    /// Como cambia de estado, el aviso sale una sola vez.
    pub fn revisar(&mut self, ahora_s: f64, silencio_max_s: f64) -> Vec<Evento> {
        let mut eventos = Vec::new();
        for (unidad, ficha) in self.fichas.iter_mut() {
            let silencio_s = ahora_s - ficha.ultimo_ping_s;
            if ficha.estado == Estado::Conectada && silencio_s > silencio_max_s {
                ficha.estado = Estado::SinSenal;
                eventos.push(Evento::UnidadSinSenal {
                    unidad: unidad.clone(),
                    ultimo_nodo: ficha.ultimo_nodo,
                    silencio_s,
                });
            }
        }
        eventos
    }
}
