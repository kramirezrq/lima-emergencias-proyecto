//! Hito 2: radio con perdida, latencia, acuse y reintentos.
use agente_enlace_de_campo::EnlaceDeCampo;
use lima_contratos::{Agente, Contexto, Doctrina, Evento, MapaDeLima, Mensaje};

/// Crea una doctrina con la probabilidad de perdida de radio configurada.
fn doctrina(perdida_radio: f32) -> Doctrina {
    let mut d = Doctrina::desde_json(include_str!("../../../datos/doctrina.json"))
        .expect("doctrina.json valida");
    d.enlace.perdida_radio = perdida_radio;
    d.enlace.confirmacion_max_s = 10.0;
    d.enlace.reintentos_max = 2;
    // El silencio de GPS no interviene en estas pruebas.
    d.enlace.silencio_max_s = 1.0e9;
    d
}

/// Carga el mapa de prueba desde los datos del proyecto.
fn mapa() -> MapaDeLima {
    MapaDeLima::desde_json(include_str!("../../../datos/mapa_ejemplo.json")).expect("mapa valido")
}

/// Decodifica un mensaje JSON y lo entrega al agente con contexto actual.
fn entregar(agente: &mut EnlaceDeCampo, json: &str, doc: &Doctrina, mapa: &MapaDeLima) -> Vec<Evento> {
    let msg: Mensaje = serde_json::from_str(json).expect("evento valido");
    let ctx = Contexto { ahora_s: msg.t, doctrina: doc, mapa };
    agente.manejar(&msg, &ctx)
}

/// Corre ticks cada 5 s entre dos instantes y devuelve (instante, evento) de todo lo publicado.
fn correr(agente: &mut EnlaceDeCampo, desde: u32, hasta: u32, doc: &Doctrina, mapa: &MapaDeLima) -> Vec<(u32, Evento)> {
    let mut salida = Vec::new();
    for t in (desde..=hasta).step_by(5) {
        let ctx = Contexto { ahora_s: f64::from(t), doctrina: doc, mapa };
        salida.extend(agente.al_tick(&ctx).into_iter().map(|e| (t, e)));
    }
    salida
}

/// Asignacion de ejemplo que usan las pruebas de radio.
const ASIGNADA: &str = r#"{"ev":"UnidadAsignada","t":10.0,"unidad":"AMB-02","incidente":"INC-017"}"#;

/// Con perdida 0 la orden termina en OrdenConfirmada con un solo intento.
#[test]
fn sin_perdida_toda_orden_se_confirma_al_primer_intento() {
    let (doc, mapa) = (doctrina(0.0), mapa());
    let mut agente = EnlaceDeCampo::default();
    for unidad in ["AMB-01", "AMB-02", "BOM-07", "POL-03"] {
        let json = format!(r#"{{"ev":"UnidadAsignada","t":10.0,"unidad":"{unidad}","incidente":"INC-017"}}"#);
        assert!(entregar(&mut agente, &json, &doc, &mapa).is_empty());
    }
    let salida = correr(&mut agente, 10, 60, &doc, &mapa);
    assert_eq!(salida.len(), 4, "una confirmacion por orden: {salida:?}");
    for (t, evento) in &salida {
        assert!(matches!(evento, Evento::OrdenConfirmada { intentos: 1, .. }), "{evento:?}");
        assert!(*t <= 15, "el acuse llega dentro de la espera maxima");
    }
}

/// Con perdida total se hacen todos los intentos y sale una unica OrdenSinRespuesta.
#[test]
fn con_perdida_total_se_agotan_los_reintentos_y_se_avisa_una_sola_vez() {
    let (doc, mapa) = (doctrina(1.0), mapa());
    let mut agente = EnlaceDeCampo::default();
    entregar(&mut agente, ASIGNADA, &doc, &mapa);
    let salida = correr(&mut agente, 10, 120, &doc, &mapa);
    assert_eq!(salida.len(), 1, "un solo aviso: {salida:?}");
    // Envio a los 10 s, reintentos a los 20 y 30 s; a los 40 s se da por perdida.
    assert_eq!(salida[0].0, 40);
    assert!(matches!(&salida[0].1, Evento::OrdenSinRespuesta { intentos: 3, .. }), "{:?}", salida[0].1);
}

/// Una asignacion que pertenece a un plan no se transmite hasta que llega PlanAprobado.
#[test]
fn la_orden_de_un_plan_espera_su_aprobacion() {
    let (doc, mapa) = (doctrina(0.0), mapa());
    let mut agente = EnlaceDeCampo::default();
    let con_plan = r#"{"ev":"UnidadAsignada","t":10.0,"unidad":"AMB-02","incidente":"INC-017","plan_id":7}"#;
    entregar(&mut agente, con_plan, &doc, &mapa);
    assert!(correr(&mut agente, 10, 50, &doc, &mapa).is_empty(), "sin aprobacion no se transmite");
    entregar(&mut agente, r#"{"ev":"PlanAprobado","t":55.0,"plan_id":7}"#, &doc, &mapa);
    let salida = correr(&mut agente, 55, 80, &doc, &mapa);
    assert_eq!(salida.len(), 1);
    assert!(matches!(&salida[0].1, Evento::OrdenConfirmada { intentos: 1, .. }));
}

/// Si el plan ya estaba aprobado, la asignacion se transmite sin esperar.
#[test]
fn la_asignacion_de_un_plan_ya_aprobado_se_transmite_de_inmediato() {
    let (doc, mapa) = (doctrina(0.0), mapa());
    let mut agente = EnlaceDeCampo::default();
    entregar(&mut agente, r#"{"ev":"PlanAprobado","t":5.0,"plan_id":7}"#, &doc, &mapa);
    let con_plan = r#"{"ev":"UnidadAsignada","t":10.0,"unidad":"AMB-02","incidente":"INC-017","plan_id":7}"#;
    entregar(&mut agente, con_plan, &doc, &mapa);
    assert_eq!(correr(&mut agente, 10, 30, &doc, &mapa).len(), 1);
}

/// Recibir dos veces la misma asignacion no abre dos ordenes.
#[test]
fn una_asignacion_repetida_no_duplica_la_orden() {
    let (doc, mapa) = (doctrina(0.0), mapa());
    let mut agente = EnlaceDeCampo::default();
    entregar(&mut agente, ASIGNADA, &doc, &mapa);
    entregar(&mut agente, ASIGNADA, &doc, &mapa);
    assert_eq!(correr(&mut agente, 10, 60, &doc, &mapa).len(), 1);
}

/// Con perdida intermedia hay ordenes confirmadas y perdidas; dos corridas dan exactamente lo mismo.
#[test]
fn misma_semilla_mismos_eventos() {
    let (doc, mapa) = (doctrina(0.6), mapa());
    let corrida = || {
        let mut agente = EnlaceDeCampo::default();
        for n in (1..=20).rev() {
            let json = format!(r#"{{"ev":"UnidadAsignada","t":10.0,"unidad":"U-{n:02}","incidente":"INC-1"}}"#);
            entregar(&mut agente, &json, &doc, &mapa);
        }
        let salida = correr(&mut agente, 10, 120, &doc, &mapa);
        serde_json::to_string(&salida).expect("salida serializable")
    };
    let (primera, segunda) = (corrida(), corrida());
    assert_eq!(primera, segunda);
    assert!(primera.contains("OrdenConfirmada") && primera.contains("OrdenSinRespuesta"), "{primera}");
    assert_eq!(primera.matches(r#""ev":"Orden"#).count(), 20, "cada orden termina en un solo evento");
}
