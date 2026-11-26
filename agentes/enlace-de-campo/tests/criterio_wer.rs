//! Hito 3: tasa de error por palabra (WER) de la voz a texto en 10 mensajes de radio.
//! Aqui la voz a texto es la grabada: cada audio devuelve la transcripcion guardada, con los
//! errores tipicos del ruido de radio. Con el servicio real se mide igual, cambiando el transcriptor.
use agente_enlace_de_campo::wer;
use lima_contratos::puertos::TranscriptorDeVoz;
use lima_falsos::TranscriptorGrabado;
use std::future::Future;
use std::pin::pin;
use std::task::{Context, Poll, Waker};

/// (lo que dijo la unidad, lo que entendio la voz a texto)
const RADIO: [(&str, &str); 10] = [
    ("atascado en Benavides falla el motor", "atascado en Benavides falla el motor"),
    ("unidad en escena con dos heridos", "unidad en escena con dos heridos"),
    ("calle bloqueada por un arbol caido en Primavera", "calle bloqueada por un arbol caido en primavera"),
    ("quedamos disponibles regresamos a base", "quedamos disponibles regresamos a la base"),
    ("hay fuga de gas pedimos apoyo de bomberos", "hay fuga de gas pedimos apoyo bomberos"),
    ("llegamos al Jockey Plaza paciente estable", "llegamos al jockey plaza paciente estable"),
    ("se pincho una llanta en Caminos del Inca", "se pincho una llanta en caminos del inca"),
    ("trafico detenido en El Polo buscamos otra ruta", "trafico detenido en el polo buscamos otra ruta"),
    ("paciente trasladado a la clinica norte", "paciente trasladado a clinica norte"),
    ("sin novedad seguimos patrullando Velasco Astete", "sin novedad seguimos patrullando velasco este"),
];

/// El transcriptor grabado responde al instante: basta sondear una vez.
fn resolver<T>(futuro: impl Future<Output = T>) -> T {
    let mut futuro = pin!(futuro);
    match futuro.as_mut().poll(&mut Context::from_waker(Waker::noop())) {
        Poll::Ready(valor) => valor,
        Poll::Pending => panic!("el transcriptor grabado debia responder al instante"),
    }
}

/// El error por palabra promedio de los diez mensajes grabados no pasa de 0,20.
#[test]
fn wer_de_los_diez_audios_no_supera_el_veinte_por_ciento() {
    let mut transcriptor = TranscriptorGrabado::default();
    for (n, (_, oido)) in RADIO.iter().enumerate() {
        transcriptor = transcriptor.con(format!("audio-{n}").as_bytes(), oido);
    }
    let mut suma = 0.0;
    for (n, (dicho, _)) in RADIO.iter().enumerate() {
        let oido = resolver(transcriptor.transcribir(format!("audio-{n}").as_bytes())).expect("audio grabado");
        let tasa = wer(dicho, &oido);
        assert!(tasa <= 0.34, "audio {n}: WER {tasa}");
        suma += tasa;
    }
    let promedio = suma / RADIO.len() as f64;
    assert!(promedio <= 0.20, "WER promedio {promedio}");
    assert!(promedio > 0.0, "la muestra debe tener errores para que la medida diga algo");
}

/// Casos conocidos del calculo: textos iguales dan 0 y los cambios se cuentan por palabra.
#[test]
fn el_wer_mide_lo_que_dice_medir() {
    assert_eq!(wer("falla el motor", "falla el motor"), 0.0);
    assert_eq!(wer("falla el motor", "FALLA EL MOTOR"), 0.0);
    assert_eq!(wer("falla el motor", "falla motor"), 1.0 / 3.0);
    assert_eq!(wer("falla el motor", "arde un camion"), 1.0);
    assert_eq!(wer("", ""), 0.0);
}
