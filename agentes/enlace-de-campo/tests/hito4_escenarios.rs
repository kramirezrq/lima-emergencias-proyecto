//! Hito 4: el agente corre igual en el simulador y en el ejecutor tokio del nucleo.
//! Los temporizadores de silencio y de acuse usan el tiempo virtual, nunca el reloj del sistema.
use agente_enlace_de_campo::EnlaceDeCampo;
use lima_adaptadores_canales_tokio::{ordenar_canonico, Configuracion, Ejecutor};
use lima_contratos::{Agente, Doctrina, MapaDeLima, Mensaje};
use lima_falsos::{InterpreteGrabado, UnidadFalsa};
use lima_simulador::{verificar, Escenario, Esperado, Simulador};
use std::sync::Arc;

/// Mapa de ejemplo del curso.
const MAPA: &str = include_str!("../../../datos/mapa_ejemplo.json");
/// Doctrina del curso: umbrales de silencio, espera, reintentos y confianza.
const DOCTRINA: &str = include_str!("../../../datos/doctrina.json");
/// Escenario del profesor: una ambulancia queda sin GPS dentro de un tunel.
const TUNEL: &str = include_str!("../../../escenarios/ambulancia_sin_senal_en_tunel.json");
/// Escenario del profesor: averia por radio y un mensaje con una orden embebida.
const RADIO: &str = include_str!("../../../escenarios/radio_averia_y_orden_embebida.json");

/// Lo que este agente publica o debe impedir. El resto del escenario es de otros equipos.
const DE_E10: [&str; 8] = [
    "UnidadSinSenal", "SenalRecuperada", "OrdenConfirmada", "OrdenSinRespuesta",
    "ReporteDeCampo", "UnidadAveriada", "CalleCerrada", "OrdenCierre",
];

/// Decodifica un escenario desde JSON.
fn escenario(json: &str) -> Escenario {
    serde_json::from_str(json).expect("escenario valido")
}

/// Extrae de un escenario solo los eventos esperados que publica el Enlace de campo.
fn esperados_de_e10(e: &Escenario) -> Vec<Esperado> {
    e.esperados.iter().filter(|x| DE_E10.contains(&x.ev.as_str())).cloned().collect()
}

/// El agente real con el modelo grabado, mas una unidad de prueba por cada unidad del escenario.
/// Las fallas de tipo silencio_gps las ejecuta este banco, como indica el escenario.
fn agentes(e: &Escenario) -> Vec<Box<dyn Agente + Send>> {
    let grabado = InterpreteGrabado::desde_json(include_str!("../../../datos/radio_grabada.json"))
        .expect("radio grabada valida");
    let mut lista: Vec<Box<dyn Agente + Send>> = vec![Box::new(EnlaceDeCampo::con_interprete(grabado))];
    for u in &e.unidades {
        let silencio = e.fallas.iter().find(|f| f.tipo == "silencio_gps" && f.unidad.as_deref() == Some(u.id.0.as_str()));
        let unidad = UnidadFalsa::nueva(&u.id.0, u.nodo.0);
        lista.push(Box::new(match silencio {
            Some(f) => unidad.calla_entre(f.t, f.hasta_s.unwrap_or(f64::MAX)),
            None => unidad,
        }));
    }
    lista
}

/// Ejecuta un escenario usando el simulador síncrono y devuelve todos los mensajes.
fn con_simulador(e: &Escenario) -> Vec<Mensaje> {
    let mapa = MapaDeLima::desde_json(MAPA).expect("mapa");
    let doctrina = Doctrina::desde_json(DOCTRINA).expect("doctrina");
    let mut sim = Simulador::nuevo(&mapa, &doctrina, e.tick_s, e.duracion_s);
    for agente in agentes(e) {
        sim.registrar(agente);
    }
    e.entradas.iter().cloned().for_each(|m| sim.inyectar(m));
    sim.ejecutar().expect("simulacion")
}

/// Ejecuta un escenario usando el ejecutor tokio asíncrono y devuelve todos los mensajes.
async fn con_tokio(e: &Escenario) -> Vec<Mensaje> {
    let mapa = Arc::new(MapaDeLima::desde_json(MAPA).expect("mapa"));
    let doctrina = Arc::new(Doctrina::desde_json(DOCTRINA).expect("doctrina"));
    let mut ejecutor = Ejecutor::nuevo(mapa, doctrina, Configuracion::nueva(e.tick_s, e.duracion_s));
    for agente in agentes(e) {
        ejecutor.registrar(agente);
    }
    e.entradas.iter().cloned().for_each(|m| ejecutor.inyectar(m));
    ejecutor.ejecutar().await.expect("ejecucion")
}

/// Los dos escenarios dan los mismos eventos en el simulador y en tokio, y repetir no cambia nada.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn los_escenarios_de_e10_dan_lo_mismo_en_el_simulador_y_en_tokio() {
    for json in [TUNEL, RADIO] {
        let e = escenario(json);
        let esperado = ordenar_canonico(con_simulador(&e)).expect("orden");
        let obtenido = ordenar_canonico(con_tokio(&e).await).expect("orden");
        assert_eq!(esperado, obtenido, "{}", e.nombre);
        verificar(&obtenido, &esperados_de_e10(&e)).unwrap_or_else(|f| panic!("{}: {f:?}", e.nombre));
        // Repetir la corrida concurrente da exactamente lo mismo.
        assert_eq!(obtenido, ordenar_canonico(con_tokio(&e).await).expect("orden"), "{}", e.nombre);
    }
}

/// En el tunel sale un solo UnidadSinSenal (a los 90 s) y un SenalRecuperada (a los 100 s).
#[test]
fn el_tunel_avisa_una_vez_y_se_recupera() {
    let e = escenario(TUNEL);
    let registro = con_simulador(&e);
    let de = |ev: &str| -> Vec<f64> {
        registro.iter().filter(|m| m.evento.nombre() == ev).map(|m| m.t).collect()
    };
    // Ultimo ping a los 55 s; con 30 s de silencio maximo el aviso sale en el tick de los 90 s.
    assert_eq!(de("UnidadSinSenal"), vec![90.0]);
    assert_eq!(de("SenalRecuperada"), vec![100.0]);
}
