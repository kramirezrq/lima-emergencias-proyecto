mod comun;
use agente_admision::{wer::calcular_wer, Admision, ErrorAdmision};
use comun::*;
use lima_contratos::*;
use std::sync::atomic::Ordering;

#[test]
fn wav_malformado_estereo_fuera_de_duracion_o_truncado_no_llama_servicios() {
    let (mapa, doctrina) = (mapa(), doctrina());
    let ctx = Contexto { mapa: &mapa, doctrina: &doctrina, ahora_s: 0.0 };
    let mut estereo = audio();
    estereo[22] = 2;
    let mut frecuencia = audio();
    frecuencia[24] = 0;
    let mut truncado = audio();
    truncado.pop();
    let mut corto = audio();
    corto.truncate(100);
    corto[4..8].copy_from_slice(&92u32.to_le_bytes());
    corto[40..44].copy_from_slice(&56u32.to_le_bytes());
    for bytes in
        [vec![], b"no es WAV".to_vec(), estereo, frecuencia, truncado, corto, vec![0; 2 * 1024 * 1024 + 1]]
    {
        let (voz, extractor) = (Voz::default(), Extractor::nuevo(vec![json()]));
        let mut a = Admision::default();
        assert_eq!(
            esperar(a.recibir_audio(&llamada(), &bytes, &voz, &extractor, &ctx)),
            Err(ErrorAdmision::Audio)
        );
        assert_eq!(voz.llamadas.load(Ordering::SeqCst), 0);
        assert_eq!(extractor.llamadas.load(Ordering::SeqCst), 0);
        assert!(matches!(a.al_tick(&ctx)[0], Evento::LlamadaDescartada { .. }));
    }
}

#[test]
fn metrica_de_veinte_transcripciones_grabadas_no_es_un_ensayo_de_asr() {
    let (mut ponderado, mut palabras) = (0.0, 0usize);
    for i in 1..=20 {
        let referencia = format!("Hay un incendio en la avenida {i} sin heridos hoy");
        let grabada = referencia.replace("incendio", "accidente");
        let n = referencia.split_whitespace().count();
        let wer = calcular_wer(&referencia, &grabada).unwrap();
        assert!((wer - 10.0).abs() < 1e-9);
        ponderado += wer * n as f64;
        palabras += n;
    }
    assert!((ponderado / palabras as f64 - 10.0).abs() < 1e-9);
    eprintln!("WER_METRICA: veinte pares sintéticos,10%; no motor acústico ni20audios reales");
}

#[test]
fn wer_distingue_errores_de_palabra_de_errores_de_caracter_y_permite_inserciones() {
    assert_eq!(calcular_wer("incendio", "incendios").unwrap(), 100.0);
    assert_eq!(calcular_wer("uno", "uno dos tres").unwrap(), 200.0);
    assert!(calcular_wer(" ", "texto").is_err());
}
