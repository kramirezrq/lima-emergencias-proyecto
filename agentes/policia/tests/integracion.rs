//! Escenarios de integración de E3 (`agentes/policia/escenarios/integracion/`). Necesitan agentes
//! de otros equipos, así que aquí solo se verifica la PARTE DE E3: los esperados de cierres y
//! reaperturas y los de las patrullas, corridos con los agentes reales de E3 y los dobles de
//! prueba disponibles. Los esperados de ambulancias, bomberos, planes y réplicas se cumplen
//! recién cuando corran los agentes reales de E1, E2, E5, E7 y E8.
mod comun;
use comun::{correr, escenario};
use lima_simulador::{verificar, Escenario, Esperado};
use std::path::PathBuf;

fn integracion() -> Vec<(String, Escenario)> {
    let carpeta = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("escenarios/integracion");
    let mut nombres: Vec<String> = std::fs::read_dir(&carpeta)
        .expect("carpeta de integración")
        .map(|e| e.expect("entrada").path())
        .filter(|p| p.extension().is_some_and(|x| x == "json"))
        .map(|p| p.file_stem().and_then(|s| s.to_str()).expect("nombre").to_string())
        .collect();
    nombres.sort();
    nombres.into_iter().map(|n| (n.clone(), escenario(&format!("nuestro/integracion/{n}")))).collect()
}

/// Esperados que dependen solo de E3: eventos de calles y posiciones de patrullas.
fn de_e3(esperados: &[Esperado]) -> Vec<Esperado> {
    let de_calles = |e: &Esperado| e.ev == "CalleCerrada" || e.ev == "CalleReabierta";
    let de_patrulla =
        |e: &Esperado| e.campos.get("unidad").and_then(|u| u.as_str()).is_some_and(|u| u.starts_with("PAT-"));
    esperados.iter().filter(|e| de_calles(e) || de_patrulla(e)).cloned().collect()
}

#[test]
fn hay_tres_escenarios_y_cada_uno_carga_y_pide_otro_equipo() {
    let todos = integracion();
    assert_eq!(todos.len(), 3);
    for (archivo, e) in &todos {
        assert_eq!(&e.nombre, archivo, "nombre distinto del archivo");
        assert!(e.requiere.iter().any(|r| r == "policia") && e.requiere.iter().any(|r| r == "infraestructura"));
        assert!(e.requiere.len() > 2, "{archivo}: un escenario de integración pide al menos otro equipo");
    }
}

#[test]
fn la_parte_de_e3_ya_se_cumple_con_los_agentes_reales_de_e3() {
    for (archivo, e) in integracion() {
        let propios = de_e3(&e.esperados);
        assert!(!propios.is_empty(), "{archivo}: sin esperados de E3");
        verificar(&correr(&e), &propios).unwrap_or_else(|f| panic!("{archivo}: {f:#?}"));
    }
}

#[test]
fn la_corrida_de_la_parte_de_e3_es_determinista() {
    for (archivo, e) in integracion() {
        assert_eq!(correr(&e), correr(&e), "{archivo}");
    }
}
