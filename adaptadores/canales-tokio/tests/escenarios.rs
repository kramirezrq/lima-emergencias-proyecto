//! Los escenarios dorados que corren con falsos deben dar los mismos eventos en el simulador
//! síncrono y en el ejecutor `tokio` (como multiconjunto: se normaliza el orden).

use lima_adaptadores_canales_tokio::{ordenar_canonico, Configuracion, Ejecutor};
use lima_contratos::{Doctrina, MapaDeLima, Mensaje};
use lima_falsos::{ClinicaFalsa, TriajeFalso};
use lima_simulador::{verificar, Escenario, Simulador};
use std::fs;
use std::path::PathBuf;
use std::sync::Arc;

const MAPA: &str = include_str!("../../../datos/mapa_ejemplo.json");
const DOCTRINA: &str = include_str!("../../../datos/doctrina.json");

fn ejecutables() -> Vec<Escenario> {
    let carpeta = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../escenarios");
    let mut archivos: Vec<PathBuf> = fs::read_dir(carpeta)
        .expect("carpeta de escenarios")
        .map(|e| e.expect("entrada").path())
        .filter(|p| p.extension().is_some_and(|x| x == "json"))
        .collect();
    archivos.sort();
    archivos
        .iter()
        .map(|p| {
            serde_json::from_str::<Escenario>(&fs::read_to_string(p).expect("lectura"))
                .expect("escenario")
        })
        .filter(|e| e.requiere.is_empty())
        .collect()
}

fn con_simulador(e: &Escenario) -> Vec<Mensaje> {
    let mapa = MapaDeLima::desde_json(MAPA).expect("mapa");
    let doctrina = Doctrina::desde_json(DOCTRINA).expect("doctrina");
    let mut sim = Simulador::nuevo(&mapa, &doctrina, e.tick_s, e.duracion_s);
    sim.registrar(Box::new(TriajeFalso::default()));
    for c in &e.clinicas {
        sim.registrar(Box::new(ClinicaFalsa::nueva(
            &c.id,
            c.libres,
            c.derivar_a.as_deref(),
        )));
    }
    e.entradas.iter().cloned().for_each(|m| sim.inyectar(m));
    sim.ejecutar().expect("simulación")
}

async fn con_tokio(e: &Escenario) -> Vec<Mensaje> {
    let mapa = Arc::new(MapaDeLima::desde_json(MAPA).expect("mapa"));
    let doctrina = Arc::new(Doctrina::desde_json(DOCTRINA).expect("doctrina"));
    let mut ejecutor =
        Ejecutor::nuevo(mapa, doctrina, Configuracion::nueva(e.tick_s, e.duracion_s));
    ejecutor.registrar(Box::new(TriajeFalso::default()));
    for c in &e.clinicas {
        ejecutor.registrar(Box::new(ClinicaFalsa::nueva(
            &c.id,
            c.libres,
            c.derivar_a.as_deref(),
        )));
    }
    e.entradas
        .iter()
        .cloned()
        .for_each(|m| ejecutor.inyectar(m));
    ejecutor.ejecutar().await.expect("ejecución")
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn mismos_eventos_que_el_simulador() {
    let escenarios = ejecutables();
    assert!(
        escenarios.len() >= 2,
        "deberían correr al menos 2 escenarios con los falsos"
    );
    for e in &escenarios {
        let esperado = ordenar_canonico(con_simulador(e)).expect("orden");
        let obtenido = ordenar_canonico(con_tokio(e).await).expect("orden");
        assert!(!obtenido.is_empty(), "{}: registro vacío", e.nombre);
        assert_eq!(esperado, obtenido, "{}", e.nombre);
        verificar(&obtenido, &e.esperados).unwrap_or_else(|f| panic!("{}: {f:?}", e.nombre));
    }
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn repetir_da_lo_mismo() {
    for e in &ejecutables() {
        let a = ordenar_canonico(con_tokio(e).await).expect("orden");
        let b = ordenar_canonico(con_tokio(e).await).expect("orden");
        assert_eq!(a, b, "{}", e.nombre);
    }
}
