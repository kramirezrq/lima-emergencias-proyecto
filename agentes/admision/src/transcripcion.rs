
use reqwest::blocking::{multipart, Client};
use serde_json::Value;
use std::path::Path;

/// Envía un audio WAV a Groq Whisper y devuelve el texto transcrito.
pub fn transcribir_audio(ruta: &Path) -> Result<String, String> {
    // Lee la API Key desde una variable de entorno.
    let clave = std::env::var("GROQ_API_KEY")
        .map_err(|_| "Falta configurar GROQ_API_KEY".to_string())?;

    // Lee el audio desde el disco.
    let audio = std::fs::read(ruta)
        .map_err(|e| format!("Error al leer el audio: {e}"))?;

    let nombre = ruta
        .file_name()
        .and_then(|n| n.to_str())
        .unwrap_or("audio.wav")
        .to_string();

    // Prepara el archivo para enviarlo a Groq.
    let archivo = multipart::Part::bytes(audio)
        .file_name(nombre)
        .mime_str("audio/wav")
        .map_err(|e| e.to_string())?;

    let formulario = multipart::Form::new()
        .part("file", archivo)
        .text("model", "whisper-large-v3-turbo")
        .text("language", "es")
        .text("response_format", "json");

    // Envía la solicitud.
    let respuesta = Client::new()
        .post("https://api.groq.com/openai/v1/audio/transcriptions")
        .bearer_auth(clave)
        .multipart(formulario)
        .send()
        .map_err(|e| format!("Error de conexión: {e}"))?
        .error_for_status()
        .map_err(|e| format!("Error de Groq: {e}"))?;

    // Extrae el texto de la respuesta.
    let json: Value = respuesta
        .json()
        .map_err(|e| format!("Respuesta JSON inválida: {e}"))?;

    json["text"]
        .as_str()
        .map(String::from)
        .ok_or_else(|| "Groq no devolvió una transcripción".to_string())
}
