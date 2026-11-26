mod comun;
#[path = "comun/asr_http.rs"]
mod http;
use agente_admision::voz_http::{MotorVoz, TranscriptorHttp, VozConAlternativa};
use comun::*;
use lima_contratos::puertos::TranscriptorDeVoz;
use std::sync::atomic::Ordering;

#[test]
fn multipart_whisper_y_parakeet_envia_wav_y_no_la_clave_en_el_cuerpo() {
    for (motor, nombre) in [
        (MotorVoz::WhisperGroq, "whisper-large-v3-turbo"),
        (MotorVoz::ParakeetLocal, "nvidia/parakeet-tdt-0.6b-v3"),
    ] {
        let (base, h) = http::servidor("200 OK", r#"{"text":"Hay un incendio sintético"}"#.into(), "");
        let v = TranscriptorHttp::nuevo(&base, "clave-sintetica", motor).unwrap();
        assert!(esperar(v.transcribir(&audio())).unwrap().contains("incendio"));
        let data = h.join().unwrap();
        let pedido = String::from_utf8_lossy(&data);
        assert!(pedido.starts_with("POST /v1/audio/transcriptions "));
        let (head, body) = pedido.split_once("\r\n\r\n").unwrap();
        assert!(head.to_lowercase().contains("authorization: bearer clave-sintetica"));
        assert!(!body.contains("clave-sintetica"));
        assert!(body.contains(nombre));
        let esperado = audio();
        assert!(data.windows(esperado.len()).any(|w| w == esperado.as_slice()));
    }
}
#[test]
fn asr_errores_y_respuesta_excesiva_no_exponen_clave_ni_cuerpo() {
    for (estado, cuerpo, cabecera) in [
        ("401 Unauthorized", "secreto-proveedor".into(), ""),
        ("302 Found", "".into(), "Location: https://example.invalid/\r\n"),
        ("200 OK", "no json".into(), ""),
        ("200 OK", r#"{"text":""}"#.into(), ""),
        ("200 OK", "x".repeat(16385), ""),
    ] {
        let (base, h) = http::servidor(estado, cuerpo, cabecera);
        let v = TranscriptorHttp::nuevo(&base, "clave-sintetica", MotorVoz::WhisperGroq).unwrap();
        let e = esperar(v.transcribir(&audio())).unwrap_err().to_string();
        assert!(!e.contains("clave-sintetica"));
        assert!(!e.contains("secreto-proveedor"));
        h.join().unwrap();
    }
}
#[test]
fn formato_y_destino_inseguro_no_disparan_peticion() {
    let v =
        TranscriptorHttp::nuevo("http://127.0.0.1:1/v1", "clave-sintetica", MotorVoz::WhisperGroq).unwrap();
    assert!(esperar(v.transcribir(b"no audio")).unwrap_err().to_string().contains("audio ASR"));
    for base in [
        "http://example.invalid/v1",
        "https://usuario:clave@example.invalid/v1",
        "https://example.invalid/v1?k=x",
        "file:///tmp/voz",
    ] {
        assert!(TranscriptorHttp::nuevo(base, "clave-sintetica", MotorVoz::WhisperGroq).is_err());
    }
    assert!(TranscriptorHttp::nuevo(
        "https://example.invalid/v1",
        "clave-sintetica",
        MotorVoz::ParakeetLocal
    )
    .is_err());
}
#[test]
fn alternativa_de_voz_solo_tras_fallo_y_ningun_motor_recibe_audio_invalido() {
    let v =
        VozConAlternativa { principal: Voz { fallar: true, ..Voz::default() }, alternativa: Voz::default() };
    assert!(esperar(v.transcribir(&audio())).is_ok());
    assert_eq!(v.principal.llamadas.load(Ordering::SeqCst), 1);
    assert_eq!(v.alternativa.llamadas.load(Ordering::SeqCst), 1);
    assert!(esperar(v.transcribir(b"no audio")).is_err());
    assert_eq!(v.principal.llamadas.load(Ordering::SeqCst), 1);
    assert_eq!(v.alternativa.llamadas.load(Ordering::SeqCst), 1);
}
