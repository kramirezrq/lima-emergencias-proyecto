//! Escenarios dorados con los agentes REALES de E3 en el simulador del núcleo.
//! Los dos nuestros corren solo con Policía e Infraestructura. Los dos del profesor piden además
//! despachador, comandante y ambulancia: ahí entran dobles de prueba (ver `comun/dobles.rs`).
mod comun;
use agente_infraestructura::auditar;
use comun::{correr, escenario, nodos_visitados};
use lima_contratos::Evento;
use lima_simulador::verificar;

const NUESTROS: [&str; 2] =
    ["nuestro/patrulla_rodea_cierre_y_reapertura", "nuestro/cierre_aisla_destino_y_patrulla_espera"];
const DEL_PROFESOR: [&str; 2] = ["calle_cerrada_y_reapertura", "destino_inalcanzable"];

fn todos() -> impl Iterator<Item = &'static str> {
    NUESTROS.into_iter().chain(DEL_PROFESOR)
}

#[test]
fn los_escenarios_se_cumplen_con_los_agentes_reales_de_e3() {
    for ruta in todos() {
        let e = escenario(ruta);
        verificar(&correr(&e), &e.esperados).unwrap_or_else(|f| panic!("{ruta}: {f:#?}"));
    }
}

#[test]
fn la_corrida_es_determinista() {
    for ruta in todos() {
        let e = escenario(ruta);
        assert_eq!(correr(&e), correr(&e), "{ruta}");
    }
}

#[test]
fn todo_cierre_publicado_viene_de_una_orden() {
    for ruta in todos() {
        assert_eq!(auditar(&correr(&escenario(ruta))), Ok(()), "{ruta}");
    }
}

#[test]
fn nuestros_escenarios_solo_piden_los_agentes_de_e3() {
    for ruta in NUESTROS {
        assert_eq!(escenario(ruta).requiere, vec!["policia".to_string(), "infraestructura".to_string()], "{ruta}");
    }
}

#[test]
fn la_patrulla_rodea_la_calle_cerrada_por_benavides() {
    let registro = correr(&escenario(NUESTROS[0]));
    assert_eq!(nodos_visitados(&registro, "PAT-01"), vec![9, 10, 6, 7, 11], "la ruta directa era 9, 10, 11");
}

#[test]
fn con_el_destino_aislado_la_patrulla_no_se_mueve_hasta_la_reapertura() {
    let registro = correr(&escenario(NUESTROS[1]));
    assert_eq!(nodos_visitados(&registro, "PAT-01"), vec![9, 10, 11]);
    let reapertura = registro.iter().find(|m| matches!(m.evento, Evento::CalleReabierta { .. })).expect("reapertura").t;
    let se_movio =
        registro.iter().find(|m| matches!(&m.evento, Evento::UnidadEn { nodo, .. } if nodo.0 != 9)).expect("sale").t;
    assert!(se_movio > reapertura, "salió en {se_movio}, la calle se reabrió en {reapertura}");
}

/// `destino_inalcanzable` del profesor: con las dos calles del hospital cerradas la ambulancia
/// (exceptuada) llega igual y la patrulla (no exceptuada) nunca llega, sin colgar la simulación.
#[test]
fn la_ambulancia_llega_al_destino_aislado_y_la_patrulla_no() {
    let registro = correr(&escenario("destino_inalcanzable"));
    assert_eq!(nodos_visitados(&registro, "AMB-01").last(), Some(&11));
    assert_eq!(nodos_visitados(&registro, "PAT-01"), vec![9], "la patrulla espera en su sitio");
    let ultimo = registro.last().expect("registro").t;
    assert_eq!(ultimo, 300.0, "la simulación corre hasta el final");
    assert!(registro.iter().all(|m| !matches!(m.evento, Evento::UnidadAveriada { .. })));
}

/// Todo JSON de `agentes/policia/escenarios/` debe cargar como `lima_simulador::Escenario`, llamarse
/// igual que su archivo (la misma regla que `simulador/tests/escenarios.rs`) y estar en `NUESTROS`,
/// para que ningún escenario nuevo quede sin correr.
#[test]
fn cada_json_de_la_carpeta_carga_en_el_simulador_y_se_corre() {
    let carpeta = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("escenarios");
    let mut nombres: Vec<String> = std::fs::read_dir(&carpeta)
        .expect("carpeta de escenarios de E3")
        .map(|e| e.expect("entrada").path())
        .filter(|p| p.extension().is_some_and(|x| x == "json"))
        .map(|p| {
            let stem = p.file_stem().and_then(|s| s.to_str()).expect("nombre").to_string();
            assert_eq!(escenario(&format!("nuestro/{stem}")).nombre, stem, "nombre distinto del archivo");
            stem
        })
        .collect();
    nombres.sort();
    let mut esperados: Vec<String> = NUESTROS.iter().map(|r| r.trim_start_matches("nuestro/").to_string()).collect();
    esperados.sort();
    assert_eq!(nombres, esperados);
}
