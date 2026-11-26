//! Voz a texto y modelo de lenguaje reales para E10, por una API compatible con OpenAI.
//!
//! Variables de entorno:
//! - RADIO_API_KEY: la llave del servicio (obligatoria; nunca se escribe en el codigo ni en el repo).
//! - RADIO_API_BASE: direccion base (por defecto, la de Groq).
//! - RADIO_MODELO_VOZ y RADIO_MODELO_TEXTO: nombres de los modelos.
//! - RADIO_FORMATO_JSON: servidor (default) o prompt; ambos validan la respuesta.
// Armado de las peticiones y lectura de las respuestas, separado para probarlo sin red.
mod configuracion;
mod cuerpo;

use lima_contratos::puertos::{InterpreteDeRadio, TranscriptorDeVoz};
use lima_contratos::{ErrorDeContrato, ReporteBorrador};
use std::env;
use std::future::Future;
use std::time::Duration;

pub use cuerpo::{leer_borrador, leer_transcripcion, peticion_de_modelo, peticion_de_voz, INSTRUCCIONES};

/// Direccion del servicio si no se define RADIO_API_BASE.
pub const BASE_POR_DEFECTO: &str = "https://api.groq.com/openai/v1";
/// Modelo de voz a texto si no se define RADIO_MODELO_VOZ.
pub const VOZ_POR_DEFECTO: &str = "whisper-large-v3-turbo";
/// Modelo de lenguaje si no se define RADIO_MODELO_TEXTO.
pub const TEXTO_POR_DEFECTO: &str = "llama-3.3-70b-versatile";

/// Tope de cada llamada: un servicio lento no deja colgado al agente.
const TOPE: Duration = Duration::from_secs(15);

/// Conexion al servicio real: donde esta, con que llave y que modelos usa.
#[derive(Clone)]
pub struct Servicio {
    /// Direccion base, sin barra final.
    base: String,
    /// Llave del servicio. Solo vive en memoria.
    llave: String,
    /// El servidor admite response_format; la validación local nunca se desactiva.
    formato_json: bool,
    /// Nombre del modelo de voz a texto.
    modelo_voz: String,
    /// Nombre del modelo de lenguaje.
    modelo_texto: String,
}

/// Convierte cualquier falla del servicio en el error comun de los contratos.
fn error(causa: impl ToString) -> ErrorDeContrato {
    ErrorDeContrato::Servicio(causa.to_string())
}

// Construccion y llamadas al servicio.
impl Servicio {
    /// Crea la conexion con valores dados a mano (lo usan las pruebas).
    pub fn nuevo(base: &str, llave: &str, modelo_voz: &str, modelo_texto: &str) -> Self {
        Self {
            base: base.trim_end_matches('/').to_string(),
            llave: llave.to_string(),
            formato_json: true,
            modelo_voz: modelo_voz.to_string(),
            modelo_texto: modelo_texto.to_string(),
        }
    }

    /// Lee la configuracion del entorno. Sin llave no hay servicio.
    pub fn desde_entorno() -> Result<Self, ErrorDeContrato> {
        let llave = env::var("RADIO_API_KEY").map_err(|_| error("falta la variable RADIO_API_KEY"))?;
        let o = |nombre: &str, defecto: &str| env::var(nombre).unwrap_or_else(|_| defecto.to_string());
        let formato_json = configuracion::formato_json(env::var("RADIO_FORMATO_JSON"))?;
        Ok(Self::nuevo(
            &o("RADIO_API_BASE", BASE_POR_DEFECTO),
            &llave,
            &o("RADIO_MODELO_VOZ", VOZ_POR_DEFECTO),
            &o("RADIO_MODELO_TEXTO", TEXTO_POR_DEFECTO),
        )
        .con_formato_json(formato_json))
    }

    /// Compatibilidad de transporte: no elimina la validación tipada de la salida.
    pub fn con_formato_json(mut self, habilitado: bool) -> Self {
        self.formato_json = habilitado;
        self
    }

    /// Prepara una peticion POST a la ruta dada, con el tope de tiempo y la llave.
    fn pedir(&self, ruta: &str) -> ureq::Request {
        ureq::post(&format!("{}/{ruta}", self.base))
            .timeout(TOPE)
            .set("Authorization", &format!("Bearer {}", self.llave))
    }

    /// Envia el audio y devuelve el texto transcrito.
    fn transcribir_ya(&self, audio: &[u8]) -> Result<String, ErrorDeContrato> {
        let tipo = format!("multipart/form-data; boundary={}", cuerpo::LIMITE);
        let respuesta = self
            .pedir("audio/transcriptions")
            .set("Content-Type", &tipo)
            .send_bytes(&peticion_de_voz(&self.modelo_voz, audio))
            .map_err(error)?;
        leer_transcripcion(&respuesta.into_string().map_err(error)?)
    }

    /// Envia el texto al modelo y devuelve su borrador de reporte.
    fn interpretar_ya(&self, texto: &str) -> Result<ReporteBorrador, ErrorDeContrato> {
        let mut cuerpo = peticion_de_modelo(&self.modelo_texto, texto);
        if !self.formato_json {
            cuerpo.as_object_mut().expect("objeto de petición").remove("response_format");
        }
        let respuesta = self.pedir("chat/completions").send_json(cuerpo).map_err(error)?;
        leer_borrador(&respuesta.into_string().map_err(error)?)
    }
}

// Las llamadas son bloqueantes y terminan antes de devolver el futuro: el agente las usa igual
// que a las grabadas, y el tope de tiempo esta en la propia llamada.
impl TranscriptorDeVoz for Servicio {
    /// Puerto de voz a texto que usa el agente.
    fn transcribir(&self, audio: &[u8]) -> impl Future<Output = Result<String, ErrorDeContrato>> + Send {
        let resultado = self.transcribir_ya(audio);
        async move { resultado }
    }
}

// El mismo servicio visto como interprete de mensajes de radio.
impl InterpreteDeRadio for Servicio {
    /// Puerto de interpretacion que usa el agente.
    fn interpretar(
        &self,
        texto: &str,
    ) -> impl Future<Output = Result<ReporteBorrador, ErrorDeContrato>> + Send {
        let resultado = self.interpretar_ya(texto);
        async move { resultado }
    }
}
