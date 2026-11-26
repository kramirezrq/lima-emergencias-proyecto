#![allow(dead_code)]
use agente_admision::Llamada;
use lima_contratos::{
    puertos::{ExtractorDeIncidente, TranscriptorDeVoz},
    *,
};
use std::{
    collections::VecDeque,
    future::Future,
    sync::{
        atomic::{AtomicUsize, Ordering},
        Arc, Mutex,
    },
    task::{Context, Poll, Wake, Waker},
};

pub fn mapa() -> MapaDeLima {
    MapaDeLima::desde_json(include_str!("../../../../datos/mapa_ejemplo.json")).unwrap()
}
pub fn doctrina() -> Doctrina {
    Doctrina::desde_json(include_str!("../../../../datos/doctrina.json")).unwrap()
}
pub fn llamada() -> Llamada {
    Llamada { id: IncidenteId::nuevo("PRUEBA-1"), distrito: "Surco".into(), falsa_confirmada: false }
}
pub fn json() -> String {
    r#"{"tipo":"incendio","via":"Av. Primavera 2","nodo":2,"gravedad":4,"nivel_emergencia":1,"heridos":2}"#
        .into()
}
pub fn borrador() -> IncidenteBorrador {
    serde_json::from_str(&json()).unwrap()
}
pub fn audio() -> Vec<u8> {
    let n = 160_000u32;
    let mut bytes = b"RIFF".to_vec();
    bytes.extend((n + 36).to_le_bytes());
    bytes.extend(b"WAVEfmt ");
    bytes.extend(16u32.to_le_bytes());
    bytes.extend([1, 0, 1, 0]);
    bytes.extend(16000u32.to_le_bytes());
    bytes.extend(32000u32.to_le_bytes());
    bytes.extend([2, 0, 16, 0]);
    bytes.extend(b"data");
    bytes.extend(n.to_le_bytes());
    bytes.resize(44 + n as usize, 0);
    bytes
}
pub struct Voz {
    pub texto: String,
    pub fallar: bool,
    pub llamadas: AtomicUsize,
}
impl Default for Voz {
    fn default() -> Self {
        Self { texto: "Llamada sintética".into(), fallar: false, llamadas: AtomicUsize::new(0) }
    }
}
impl TranscriptorDeVoz for Voz {
    async fn transcribir(&self, _audio: &[u8]) -> Result<String, ErrorDeContrato> {
        self.llamadas.fetch_add(1, Ordering::SeqCst);
        if self.fallar {
            Err(ErrorDeContrato::Servicio("sin voz".into()))
        } else {
            Ok(self.texto.clone())
        }
    }
}
pub struct Extractor {
    respuestas: Mutex<VecDeque<String>>,
    pub llamadas: AtomicUsize,
}
impl Extractor {
    pub fn nuevo(respuestas: Vec<String>) -> Self {
        Self { respuestas: Mutex::new(respuestas.into()), llamadas: AtomicUsize::new(0) }
    }
}
impl ExtractorDeIncidente for Extractor {
    async fn extraer(&self, _texto: &str) -> Result<IncidenteBorrador, ErrorDeContrato> {
        self.llamadas.fetch_add(1, Ordering::SeqCst);
        let json = self.respuestas.lock().unwrap().pop_front().unwrap_or_default();
        Ok(serde_json::from_str(&json)?)
    }
}
struct Despertador(std::thread::Thread);
impl Wake for Despertador {
    fn wake(self: Arc<Self>) {
        self.0.unpark();
    }
}
pub fn esperar<F: Future>(f: F) -> F::Output {
    let w = Waker::from(Arc::new(Despertador(std::thread::current())));
    let mut ctx = Context::from_waker(&w);
    let mut f = std::pin::pin!(f);
    loop {
        match f.as_mut().poll(&mut ctx) {
            Poll::Ready(r) => return r,
            Poll::Pending => std::thread::park(),
        }
    }
}
