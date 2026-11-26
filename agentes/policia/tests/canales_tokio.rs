//! Hito 4: los agentes de E3 sobre `tokio` con canales `mpsc`, en el ejecutor de referencia del
//! núcleo (`adaptadores/canales-tokio`). Deben dar los mismos eventos que el simulador síncrono.
mod comun;
use comun::{agentes_para, correr, doctrina, escenario, mapa};
use lima_adaptadores_canales_tokio::{ordenar_canonico, Configuracion, Ejecutor};
use lima_contratos::Mensaje;
use lima_simulador::{verificar, Escenario};
use std::sync::Arc;

const ESCENARIOS: [&str; 4] = [
    "nuestro/patrulla_rodea_cierre_y_reapertura",
    "nuestro/cierre_aisla_destino_y_patrulla_espera",
    "calle_cerrada_y_reapertura",
    "destino_inalcanzable",
];

async fn con_tokio(e: &Escenario, capacidad_bandeja: usize) -> Vec<Mensaje> {
    let mut config = Configuracion::nueva(e.tick_s, e.duracion_s);
    config.capacidad_bandeja = capacidad_bandeja;
    let mut ejecutor = Ejecutor::nuevo(Arc::new(mapa()), Arc::new(doctrina()), config);
    for agente in agentes_para(e) {
        ejecutor.registrar(agente);
    }
    e.entradas.iter().cloned().for_each(|m| ejecutor.inyectar(m));
    ejecutor.ejecutar().await.expect("ejecución sin agentes caídos")
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn mismos_eventos_que_el_simulador() {
    for ruta in ESCENARIOS {
        let e = escenario(ruta);
        let esperado = ordenar_canonico(correr(&e)).expect("orden");
        let obtenido = ordenar_canonico(con_tokio(&e, 64).await).expect("orden");
        assert_eq!(esperado, obtenido, "{ruta}");
        verificar(&obtenido, &e.esperados).unwrap_or_else(|f| panic!("{ruta}: {f:#?}"));
    }
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn repetir_con_bandeja_minima_da_lo_mismo() {
    for ruta in ESCENARIOS {
        let e = escenario(ruta);
        let holgada = ordenar_canonico(con_tokio(&e, 64).await).expect("orden");
        for _ in 0..5 {
            assert_eq!(ordenar_canonico(con_tokio(&e, 1).await).expect("orden"), holgada, "{ruta}");
        }
    }
}

/// Hito 4 («sin bloqueos ni pérdida de mensajes en una corrida larga»): una hora de simulación con
/// 3 patrullas, 120 órdenes de cierre (con y sin plazo, algunas sobre aristas inexistentes) y 40
/// incidentes asignados. El ejecutor `tokio` debe terminar y dar el mismo registro que el simulador.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn corrida_larga_sin_bloqueos_ni_mensajes_perdidos() {
    let mut entradas = Vec::new();
    let mut semilla: u64 = 2026;
    let mut azar = |n: u64| {
        semilla = semilla.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
        (semilla >> 33) % n
    };
    for k in 0..120u64 {
        let duracion = if k % 3 == 0 { serde_json::Value::Null } else { serde_json::json!(5 + azar(300)) };
        let t = 30 * k;
        entradas.push(serde_json::json!({"t": t, "origen": "simulador", "ev": "OrdenCierre",
            "arista": azar(19), "motivo": "prueba larga", "duracion_s": duracion, "emisor": "DISTRITO"}));
    }
    for k in 0..40u64 {
        let (t, id) = (90 * k + 7, format!("INC-{k}"));
        entradas.push(serde_json::json!({"t": t, "origen": "simulador", "ev": "IncidenteReportado", "id": id,
            "tipo": "robo", "nodo": azar(12), "distrito": "Surco", "gravedad": 3, "nivel_emergencia": 1}));
        let unidad = format!("PAT-0{}", 1 + k % 3);
        entradas.push(serde_json::json!({"t": t + 1, "origen": "simulador", "ev": "UnidadAsignada",
            "unidad": unidad, "incidente": id}));
    }
    let unidades: Vec<serde_json::Value> = [(1, 9), (2, 0), (3, 7)].iter().map(|(n, nodo)|
        serde_json::json!({"id": format!("PAT-0{n}"), "tipo": "policia", "nodo": nodo, "distrito": "Surco"})).collect();
    let e: Escenario = serde_json::from_value(serde_json::json!({"nombre": "corrida_larga", "semilla": 2026,
        "tick_s": 5.0, "duracion_s": 3600.0, "requiere": ["policia", "infraestructura"],
        "unidades": unidades, "entradas": entradas, "esperados": []}))
    .expect("escenario");
    let simulado = correr(&e);
    let en_tokio = con_tokio(&e, 2).await;
    assert_eq!(simulado.len(), en_tokio.len(), "mismo número de mensajes");
    assert_eq!(ordenar_canonico(simulado.clone()).expect("orden"), ordenar_canonico(en_tokio).expect("orden"));
    let posiciones = simulado.iter().filter(|m| matches!(m.evento, lima_contratos::Evento::UnidadEn { .. })).count();
    assert_eq!(posiciones, 3 * 721, "un UnidadEn por patrulla en cada uno de los 721 ticks");
    assert_eq!(agente_infraestructura::auditar(&simulado), Ok(()));
}
