//! Escenarios dorados de E1: se corren con el `Simulador`, la ambulancia real y `ClinicaFalsa` (E9).
use agente_ambulancia::Ambulancia;
use lima_contratos::{Doctrina, MapaDeLima, Mensaje, TipoUnidad};
use lima_falsos::ClinicaFalsa;
use lima_simulador::{verificar, Escenario, Simulador};
use std::fs;
use std::path::PathBuf;

fn cargar() -> Vec<Escenario> {
    let carpeta = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("escenarios");
    let mut archivos: Vec<PathBuf> = fs::read_dir(carpeta)
        .expect("carpeta de escenarios")
        .map(|e| e.expect("entrada").path())
        .filter(|p| p.extension().is_some_and(|x| x == "json"))
        .collect();
    archivos.sort();
    archivos
        .iter()
        .map(|p| {
            let texto = fs::read_to_string(p).expect("lectura");
            let escenario: Escenario =
                serde_json::from_str(&texto).unwrap_or_else(|e| panic!("{}: {e}", p.display()));
            assert_eq!(
                p.file_stem().and_then(|s| s.to_str()),
                Some(escenario.nombre.as_str())
            );
            escenario
        })
        .collect()
}

fn correr(escenario: &Escenario) -> Vec<Mensaje> {
    let mapa =
        MapaDeLima::desde_json(include_str!("../../../datos/mapa_ejemplo.json")).expect("mapa");
    let doctrina =
        Doctrina::desde_json(include_str!("../../../datos/doctrina.json")).expect("doctrina");
    let mut sim = Simulador::nuevo(&mapa, &doctrina, escenario.tick_s, escenario.duracion_s);
    for u in escenario
        .unidades
        .iter()
        .filter(|u| u.tipo == TipoUnidad::Ambulancia)
    {
        sim.registrar(Box::new(Ambulancia::nueva(&u.id.0, u.nodo)));
    }
    for c in &escenario.clinicas {
        sim.registrar(Box::new(ClinicaFalsa::nueva(
            &c.id,
            c.libres,
            c.derivar_a.as_deref(),
        )));
    }
    escenario
        .entradas
        .iter()
        .cloned()
        .for_each(|m| sim.inyectar(m));
    sim.ejecutar().expect("simulación")
}

#[test]
fn hay_al_menos_dos_escenarios_dorados() {
    assert!(cargar().len() >= 2);
}

#[test]
fn los_escenarios_de_e1_se_cumplen() {
    for escenario in &cargar() {
        verificar(&correr(escenario), &escenario.esperados)
            .unwrap_or_else(|f| panic!("{}: {f:?}", escenario.nombre));
    }
}

#[test]
fn la_simulacion_es_determinista() {
    for escenario in cargar() {
        assert_eq!(
            correr(&escenario),
            correr(&escenario),
            "{}",
            escenario.nombre
        );
    }
}
