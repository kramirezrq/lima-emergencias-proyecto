//! Transporte ASR compatible con audio/transcriptions; no instala un motor ni simula audio.
use lima_contratos::{puertos::TranscriptorDeVoz, ErrorDeContrato};
use reqwest::{
    blocking::{multipart, Client},
    Url,
};
use serde_json::Value;
use std::{io::Read, time::Duration};

fn error(m: &str) -> ErrorDeContrato {
    ErrorDeContrato::Servicio(m.into())
}

pub enum MotorVoz {
    WhisperGroq,
    ParakeetLocal,
}

/// Parakeet requiere un adaptador local que exponga este contrato HTTP; no se presupone instalado.
/// La clave queda sólo en memoria/cabecera; no implementa Debug.
pub struct TranscriptorHttp {
    cliente: Client,
    destino: Url,
    modelo: &'static str,
    clave: String,
}
impl TranscriptorHttp {
    pub fn nuevo(base: &str, clave: &str, motor: MotorVoz) -> Result<Self, ErrorDeContrato> {
        let u = Url::parse(base).map_err(|_| error("dirección ASR inválida"))?;
        let local = matches!(u.host_str(), Some("127.0.0.1" | "localhost" | "[::1]"));
        if !(u.scheme() == "https" || (u.scheme() == "http" && local))
            || !u.username().is_empty()
            || u.password().is_some()
            || u.query().is_some()
            || u.fragment().is_some()
            || clave.is_empty()
            || matches!(motor, MotorVoz::ParakeetLocal) && !local
        {
            return Err(error("configuración ASR inválida"));
        }
        let destino = Url::parse(&format!("{}/audio/transcriptions", base.trim_end_matches('/')))
            .map_err(|_| error("ruta ASR inválida"))?;
        let cliente = Client::builder()
            .timeout(Duration::from_secs(15))
            .redirect(reqwest::redirect::Policy::none())
            .build()
            .map_err(|_| error("cliente ASR no disponible"))?;
        let modelo = match motor {
            MotorVoz::WhisperGroq => "whisper-large-v3-turbo",
            MotorVoz::ParakeetLocal => "nvidia/parakeet-tdt-0.6b-v3",
        };
        Ok(Self { cliente, destino, modelo, clave: clave.into() })
    }
    fn solicitar(&self, audio: &[u8]) -> Result<String, ErrorDeContrato> {
        if !crate::wav::valido(audio) {
            return Err(error("audio ASR fuera de formato/límite"));
        }
        let archivo = multipart::Part::bytes(audio.to_vec())
            .file_name("llamada-sintetica.wav")
            .mime_str("audio/wav")
            .map_err(|_| error("tipo ASR inválido"))?;
        let formulario = multipart::Form::new()
            .part("file", archivo)
            .text("model", self.modelo)
            .text("language", "es")
            .text("response_format", "json");
        let r = self
            .cliente
            .post(self.destino.clone())
            .bearer_auth(&self.clave)
            .multipart(formulario)
            .send()
            .map_err(|_| error("ASR no disponible"))?;
        if !r.status().is_success() {
            return Err(error("ASR rechazó la petición"));
        }
        let mut datos = Vec::new();
        r.take(16385).read_to_end(&mut datos).map_err(|_| error("ASR no legible"))?;
        if datos.len() > 16384 {
            return Err(error("respuesta ASR excesiva"));
        }
        let v: Value = serde_json::from_slice(&datos).map_err(|_| error("envoltura ASR inválida"))?;
        let texto = v["text"]
            .as_str()
            .filter(|s| !s.trim().is_empty() && s.len() <= 8192)
            .ok_or_else(|| error("texto ASR vacío o excesivo"))?;
        Ok(texto.into())
    }
}
impl TranscriptorDeVoz for TranscriptorHttp {
    async fn transcribir(&self, audio: &[u8]) -> Result<String, ErrorDeContrato> {
        self.solicitar(audio)
    }
}

pub struct VozConAlternativa<P, A> {
    pub principal: P,
    pub alternativa: A,
}
impl<P: TranscriptorDeVoz + Sync, A: TranscriptorDeVoz + Sync> TranscriptorDeVoz for VozConAlternativa<P, A> {
    async fn transcribir(&self, audio: &[u8]) -> Result<String, ErrorDeContrato> {
        if !crate::wav::valido(audio) {
            return Err(error("audio ASR fuera de formato/límite"));
        }
        if let Ok(t) = self.principal.transcribir(audio).await {
            if !t.trim().is_empty() && t.len() <= 8192 {
                return Ok(t);
            }
        }
        self.alternativa.transcribir(audio).await.and_then(|t| {
            if t.trim().is_empty() || t.len() > 8192 {
                Err(error("texto ASR vacío o excesivo"))
            } else {
                Ok(t)
            }
        })
    }
}
