//! Criterios de aceptación del Comandante (docs/agentes/E8-comandante.md).
//! Cada prueba corre el simulador real con el Comandante registrado y revisa el registro final.
//! Las decisiones de la persona entran como mensajes de entrada, igual que en los escenarios dorados.
use agente_comandante::Comandante;
use lima_contratos::{Doctrina, Evento, MapaDeLima, Mensaje};
use lima_simulador::Simulador;

/// Corre una simulación de 60 s con el Comandante y estas entradas `(t, json del evento)`.
fn correr(entradas: &[(f64, &str)]) -> Vec<Mensaje> {
    let mapa =
        MapaDeLima::desde_json(include_str!("../../../datos/mapa_ejemplo.json")).expect("mapa");
    let doctrina =
        Doctrina::desde_json(include_str!("../../../datos/doctrina.json")).expect("doctrina");
    let mut sim = Simulador::nuevo(&mapa, &doctrina, 10.0, 60.0);
    sim.registrar(Box::<Comandante>::default());
    for (t, json) in entradas {
        let evento: Evento = serde_json::from_str(json).expect("evento de ejemplo válido");
        sim.inyectar(Mensaje {
            t: *t,
            origen: "simulador".into(),
            evento,
        });
    }
    sim.ejecutar().expect("la simulación termina")
}

fn cuantos(registro: &[Mensaje], hay: impl Fn(&Evento) -> bool) -> usize {
    registro.iter().filter(|m| hay(&m.evento)).count()
}

const PLAN: &str =
    r#"{"ev":"PlanPropuesto","plan_id":1,"asignaciones":[],"flujo":0,"demanda_total":0}"#;
const APROBADO: &str = r#"{"ev":"PlanAprobado","plan_id":1}"#;
const INVALIDADO: &str = r#"{"ev":"PlanInvalidado","plan_id":1,"motivo":"calle cerrada"}"#;

// Criterio 1: con requiere_aprobacion = true, un plan propuesto nunca se aprueba solo.
#[test]
fn criterio_1_sin_aprobacion_humana_ningun_plan_se_aprueba() {
    let doctrina =
        Doctrina::desde_json(include_str!("../../../datos/doctrina.json")).expect("doctrina");
    assert!(
        doctrina.reglas.requiere_aprobacion,
        "esta prueba parte de una doctrina que exige aprobación"
    );
    let registro = correr(&[(10.0, PLAN)]);
    assert_eq!(
        cuantos(&registro, |e| matches!(e, Evento::PlanPropuesto { .. })),
        1
    );
    assert_eq!(
        cuantos(&registro, |e| matches!(e, Evento::PlanAprobado { .. })),
        0
    );
}

// Cuando la persona aprueba, el Comandante no duplica ni contradice la decisión.
#[test]
fn una_decision_humana_pasa_una_sola_vez() {
    let registro = correr(&[(10.0, PLAN), (20.0, APROBADO)]);
    assert_eq!(
        cuantos(&registro, |e| matches!(e, Evento::PlanAprobado { .. })),
        1
    );
    assert!(
        registro.iter().all(|m| m.origen == "simulador"),
        "el Comandante no publica por su cuenta"
    );
}

// Criterio 2: tras invalidar un plan aprobado, el Comandante no lo vuelve a aprobar.
#[test]
fn criterio_2_un_plan_invalidado_no_vuelve_a_aprobarse() {
    let registro = correr(&[(10.0, PLAN), (20.0, APROBADO), (30.0, INVALIDADO)]);
    assert_eq!(
        cuantos(&registro, |e| matches!(e, Evento::PlanInvalidado { .. })),
        1
    );
    assert_eq!(
        cuantos(&registro, |e| matches!(e, Evento::PlanAprobado { .. })),
        1
    );
    let ultimo = registro.iter().rev().find(|m| {
        matches!(
            m.evento,
            Evento::PlanAprobado { .. } | Evento::PlanInvalidado { .. }
        )
    });
    assert!(
        matches!(
            ultimo.map(|m| &m.evento),
            Some(Evento::PlanInvalidado { .. })
        ),
        "la invalidación es lo último que pasa con el plan"
    );
}

// Criterios 3, 4 y 5: posiciones, calles cerradas, unidades sin señal y reportes dudosos
// llegan al Comandante y quedan en el registro tal cual, para que la consola los dibuje.
#[test]
fn criterios_3_a_5_los_eventos_del_mapa_y_las_alertas_quedan_en_el_registro() {
    let entradas = [
        (
            10.0,
            r#"{"ev":"UnidadEn","unidad":"AMB-01","nodo":1,"restante_m":10.0}"#,
        ),
        (
            20.0,
            r#"{"ev":"CalleCerrada","arista":1,"motivo":"obra","emisor":"MML","latencia_s":1.0,"confiabilidad":0.9}"#,
        ),
        (
            30.0,
            r#"{"ev":"UnidadSinSenal","unidad":"AMB-01","ultimo_nodo":1,"silencio_s":40.0}"#,
        ),
        (
            40.0,
            r#"{"ev":"ReporteDeCampo","unidad":"AMB-01","categoria":"Averia","nodo":1,"detalle":"DUDOSO: falla el motor","confianza":0.4}"#,
        ),
    ];
    let registro = correr(&entradas);
    assert_eq!(
        registro.len(),
        entradas.len(),
        "el Comandante no agrega ni quita eventos"
    );
    assert!(registro.iter().all(|m| m.origen == "simulador"));
}
