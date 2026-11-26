use lima_contratos::{Doctrina, Evento, MapaDeLima, Mensaje};
use lima_falsos::{ClinicaFalsa, TriajeFalso};
use lima_simulador::{verificar, Escenario, Simulador};
use std::collections::HashSet;
use std::fs;
use std::path::PathBuf;

const ESCENARIOS: usize = 15;

fn cargar_todos() -> Vec<Escenario> {
    let carpeta = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../escenarios");
    let mut archivos: Vec<PathBuf> = fs::read_dir(carpeta)
        .expect("carpeta de escenarios")
        .map(|e| e.expect("entrada").path())
        .filter(|p| p.extension().is_some_and(|x| x == "json"))
        .collect();
    archivos.sort();
    archivos
        .iter()
        .map(|p| {
            let escenario: Escenario = serde_json::from_str(&fs::read_to_string(p).expect("lectura"))
                .unwrap_or_else(|e| panic!("{}: {e}", p.display()));
            assert_eq!(p.file_stem().and_then(|s| s.to_str()), Some(escenario.nombre.as_str()), "nombre distinto del archivo");
            escenario
        })
        .collect()
}

fn ejecutables() -> Vec<Escenario> {
    cargar_todos().into_iter().filter(|e| e.requiere.is_empty()).collect()
}

fn correr(escenario: &Escenario) -> Vec<Mensaje> {
    let mapa = MapaDeLima::desde_json(include_str!("../../datos/mapa_ejemplo.json")).expect("mapa");
    let doctrina = Doctrina::desde_json(include_str!("../../datos/doctrina.json")).expect("doctrina");
    let mut sim = Simulador::nuevo(&mapa, &doctrina, escenario.tick_s, escenario.duracion_s);
    sim.registrar(Box::new(TriajeFalso::default()));
    for c in &escenario.clinicas {
        sim.registrar(Box::new(ClinicaFalsa::nueva(&c.id, c.libres, c.derivar_a.as_deref())));
    }
    escenario.entradas.iter().cloned().for_each(|m| sim.inyectar(m));
    sim.ejecutar().expect("simulación")
}

#[test]
fn estan_los_quince_escenarios_dorados() {
    assert_eq!(cargar_todos().len(), ESCENARIOS);
}

#[test]
fn los_escenarios_ejecutables_se_cumplen() {
    let hechos = ejecutables();
    assert!(hechos.len() >= 2, "deberían correr al menos 2 escenarios con los falsos");
    for escenario in cargar_todos().iter().filter(|e| !e.requiere.is_empty()) {
        eprintln!("saltado {}: requiere {:?}", escenario.nombre, escenario.requiere);
    }
    for escenario in &hechos {
        verificar(&correr(escenario), &escenario.esperados).unwrap_or_else(|f| panic!("{}: {f:?}", escenario.nombre));
    }
}

#[test]
fn la_simulacion_es_determinista() {
    for escenario in ejecutables() {
        assert_eq!(correr(&escenario), correr(&escenario), "{}", escenario.nombre);
    }
}

#[test]
fn nunca_se_reserva_la_misma_cama_dos_veces() {
    for escenario in ejecutables() {
        let mut vistas = HashSet::new();
        for m in correr(&escenario) {
            let Evento::CamaReservada { clinica, cama, .. } = m.evento else { continue };
            assert!(vistas.insert((clinica, cama)), "{}: cama repetida", escenario.nombre);
        }
    }
}
