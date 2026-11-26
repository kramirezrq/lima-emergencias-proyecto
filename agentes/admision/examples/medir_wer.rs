//! Sólo ejecuta un corpus externo de20 audios autorizados; no genera voz ni referencias.
mod comun;
use agente_admision::{
    voz_http::{MotorVoz, TranscriptorHttp},
    wer::calcular_wer,
};
use lima_contratos::puertos::TranscriptorDeVoz;
use serde_json::{json, Value};
use std::{
    collections::BTreeSet,
    fs,
    io::Read,
    path::{Component, Path},
};
fn campo<'a>(v: &'a Value, k: &str) -> Result<&'a str, Box<dyn std::error::Error>> {
    v[k].as_str()
        .filter(|s| !s.trim().is_empty())
        .ok_or_else(|| comun::error("manifest inválido: faltan id/wav/referencia"))
}
fn audio(root: &Path, rel: &str) -> Result<Vec<u8>, Box<dyn std::error::Error>> {
    let p = Path::new(rel);
    if p.is_absolute() || p.components().any(|c| !matches!(c, Component::Normal(_))) {
        return Err(comun::error("wav debe ser una ruta relativa dentro del corpus"));
    }
    let root = root.canonicalize()?;
    let p = root.join(p).canonicalize()?;
    if !p.starts_with(&root) {
        return Err(comun::error("audio fuera del corpus"));
    }
    let mut datos = Vec::new();
    fs::File::open(p)?.take(2097153).read_to_end(&mut datos)?;
    if datos.len() > 2097152 {
        return Err(comun::error("audio supera2MiB"));
    }
    Ok(datos)
}
fn validar_muestras<F>(lista: &[Value], mut cargar: F) -> Result<(), Box<dyn std::error::Error>>
where
    F: FnMut(&str) -> Result<Vec<u8>, Box<dyn std::error::Error>>,
{
    if lista.len() != 20 {
        return Err(comun::error("se requieren exactamente20 muestras"));
    }
    let (mut ids, mut rutas) = (BTreeSet::new(), BTreeSet::new());
    for v in lista {
        if !ids.insert(campo(v, "id")?) || !rutas.insert(campo(v, "wav")?) {
            return Err(comun::error("id o ruta de audio repetido"));
        }
        calcular_wer(campo(v, "referencia")?, campo(v, "referencia")?)?;
    }
    let mut contenidos = BTreeSet::new();
    for v in lista {
        let bytes = cargar(campo(v, "wav")?)?;
        if !agente_admision::validar_audio_pcm(&bytes) {
            return Err(comun::error("WAV fuera del formato del corpus"));
        }
        if !contenidos.insert(bytes) {
            return Err(comun::error("contenido de audio repetido"));
        }
    }
    Ok(())
}
fn main() -> Result<(), Box<dyn std::error::Error>> {
    let nombre = std::env::args()
        .nth(1)
        .ok_or_else(|| comun::error("uso: medir_wer corpus/manifest.json; no crea audios"))?;
    let path = Path::new(&nombre);
    let mut bytes = Vec::new();
    fs::File::open(path)?.take(65537).read_to_end(&mut bytes)?;
    if bytes.len() > 65536 {
        return Err(comun::error("manifest excesivo"));
    }
    let datos: Value = serde_json::from_slice(&bytes)?;
    let lista = datos
        .as_array()
        .filter(|v| v.len() == 20)
        .ok_or_else(|| comun::error("se requieren exactamente20 audios y referencias"))?;
    validar_muestras(lista, |rel| audio(path.parent().unwrap_or(Path::new(".")), rel))?;
    let motor = match comun::variable("ADMISION_ASR_MOTOR")?.as_str() {
        "whisper" => MotorVoz::WhisperGroq,
        "parakeet" => MotorVoz::ParakeetLocal,
        _ => return Err(comun::error("motor permitido: whisper o parakeet")),
    };
    let voz = TranscriptorHttp::nuevo(
        &comun::variable("ADMISION_ASR_BASE")?,
        &comun::variable("ADMISION_ASR_KEY")?,
        motor,
    )?;
    let mut salidas = Vec::new();
    let mut aprueba = true;
    for v in lista {
        let wav = audio(path.parent().unwrap_or(Path::new(".")), campo(v, "wav")?)?;
        let texto = comun::esperar(voz.transcribir(&wav))?;
        let referencia = campo(v, "referencia")?;
        let wer = calcular_wer(referencia, &texto)?;
        aprueba &= wer <= 15.0;
        salidas.push(json!({"id":campo(v,"id")?,"wer_pct":wer}));
    }
    println!("{}", json!({"audios":20,"umbral_pct":15,"todos_dentro":aprueba,"mediciones":salidas}));
    if !aprueba {
        return Err(comun::error("WER supera15% en al menos un audio"));
    }
    Ok(())
}

#[cfg(test)]
#[path = "comun/preflight_tests.rs"]
mod preflight_tecnico_no_asr;
