use lima_contratos::puertos::{InterpreteDeRadio, TranscriptorDeVoz};
use lima_contratos::{ErrorDeContrato, ReporteBorrador};
use std::collections::HashMap;
use std::future::Future;

/// Hace de la voz a texto real: devuelve un texto fijo por cada audio. Un audio desconocido falla,
/// como un servicio que no responde.
#[derive(Default)]
pub struct TranscriptorGrabado {
    textos: HashMap<Vec<u8>, String>,
}

impl TranscriptorGrabado {
    pub fn con(mut self, audio: &[u8], texto: &str) -> Self {
        self.textos.insert(audio.to_vec(), texto.to_string());
        self
    }
}

impl TranscriptorDeVoz for TranscriptorGrabado {
    fn transcribir(&self, audio: &[u8]) -> impl Future<Output = Result<String, ErrorDeContrato>> + Send {
        let respuesta = self.textos.get(audio).cloned()
            .ok_or_else(|| ErrorDeContrato::Servicio("sin transcripción grabada para ese audio".into()));
        async move { respuesta }
    }
}

/// Hace del LLM de E10: devuelve el borrador guardado para cada texto. Un texto desconocido falla.
#[derive(Default)]
pub struct InterpreteGrabado {
    respuestas: HashMap<String, ReporteBorrador>,
}

impl InterpreteGrabado {
    pub fn con(mut self, texto: &str, borrador: ReporteBorrador) -> Self {
        self.respuestas.insert(texto.to_string(), borrador);
        self
    }

    /// Carga un archivo JSON `{ "texto": { "categoria": ..., "detalle": ..., "confianza": ... } }`.
    pub fn desde_json(texto: &str) -> Result<Self, ErrorDeContrato> {
        Ok(Self { respuestas: serde_json::from_str(texto)? })
    }
}

impl InterpreteDeRadio for InterpreteGrabado {
    fn interpretar(&self, texto: &str) -> impl Future<Output = Result<ReporteBorrador, ErrorDeContrato>> + Send {
        let respuesta = self.respuestas.get(texto).cloned()
            .ok_or_else(|| ErrorDeContrato::Servicio("sin respuesta grabada para ese texto".into()));
        async move { respuesta }
    }
}

#[cfg(test)]
mod pruebas {
    use super::*;
    use lima_contratos::CategoriaRadio;
    use std::pin::pin;
    use std::task::{Context, Poll, Waker};

    /// Los falsos responden de inmediato: basta sondear una vez, sin ejecutor.
    fn resolver<T>(futuro: impl Future<Output = T>) -> T {
        let mut futuro = pin!(futuro);
        match futuro.as_mut().poll(&mut Context::from_waker(Waker::noop())) {
            Poll::Ready(valor) => valor,
            Poll::Pending => panic!("el falso debía responder al instante"),
        }
    }

    fn averia() -> ReporteBorrador {
        ReporteBorrador { categoria: CategoriaRadio::Averia, lugar: Some("Av. Benavides".into()), detalle: "falla el motor".into(), confianza: 0.86 }
    }

    #[test]
    fn el_transcriptor_devuelve_lo_grabado_y_falla_con_lo_desconocido() {
        let t = TranscriptorGrabado::default().con(b"audio-1", "atascado en Benavides");
        assert_eq!(resolver(t.transcribir(b"audio-1")).unwrap(), "atascado en Benavides");
        assert!(resolver(t.transcribir(b"otro")).is_err());
    }

    #[test]
    fn el_interprete_devuelve_lo_grabado_y_falla_con_lo_desconocido() {
        let i = InterpreteGrabado::default().con("falla el motor", averia());
        assert_eq!(resolver(i.interpretar("falla el motor")).unwrap(), averia());
        assert!(resolver(i.interpretar("otra cosa")).is_err());
    }

    #[test]
    fn el_interprete_carga_un_json() {
        let i = InterpreteGrabado::desde_json(r#"{"falla el motor":{"categoria":"Averia","lugar":"Av. Benavides","detalle":"falla el motor","confianza":0.86}}"#).unwrap();
        assert_eq!(resolver(i.interpretar("falla el motor")).unwrap(), averia());
    }
}
