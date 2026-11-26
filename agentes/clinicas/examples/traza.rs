//! Corre un escenario dorado con el E9 real y muestra la traza de `tracing` y los eventos.
//!
//! ```text
//! RUST_LOG=agente_clinicas=debug cargo run -p agente-clinicas --example traza
//! RUST_LOG=agente_clinicas=info  cargo run -p agente-clinicas --example traza -- red_llena_riesgo_vital_espera
//! ```
use agente_clinicas::Clinicas;
use lima_contratos::{ClinicaId, Doctrina, MapaDeLima};
use lima_falsos::TriajeFalso;
use lima_simulador::{verificar, Escenario, Simulador};
use std::path::PathBuf;
use tracing_subscriber::EnvFilter;

fn main() {
    tracing_subscriber::fmt()
        .with_env_filter(EnvFilter::try_from_default_env().unwrap_or_else(|_| EnvFilter::new("agente_clinicas=info")))
        .with_target(false)
        .with_ansi(std::io::IsTerminal::is_terminal(&std::io::stdout()))
        .without_time()
        .with_writer(std::io::stdout)
        .init();
    let nombre = std::env::args().nth(1).unwrap_or_else(|| "ultima_uci_dos_ambulancias".into());
    let ruta = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("escenarios").join(format!("{nombre}.json"));
    let escenario: Escenario = serde_json::from_str(&std::fs::read_to_string(&ruta).expect("escenario")).expect("JSON");
    let mapa = MapaDeLima::desde_json(include_str!("../../../datos/mapa_ejemplo.json")).expect("mapa");
    let doctrina = Doctrina::desde_json(include_str!("../../../datos/doctrina.json")).expect("doctrina");

    let mut sim = Simulador::nuevo(&mapa, &doctrina, escenario.tick_s, escenario.duracion_s);
    sim.registrar(Box::new(TriajeFalso::default()));
    let config = escenario.clinicas.iter().map(|c| (ClinicaId::nuevo(&c.id), c.libres)).collect();
    sim.registrar(Box::new(Clinicas::con_camas(config)));
    escenario.entradas.iter().cloned().for_each(|m| sim.inyectar(m));
    let registro = sim.ejecutar().expect("simulación");

    println!("\n== Eventos de {nombre} ==");
    for m in registro.iter().filter(|m| m.origen == "clinicas" || m.origen == "simulador") {
        println!("{:>7.1} s  {:<10} {}", m.t, m.origen, serde_json::to_string(&m.evento).unwrap());
    }
    match verificar(&registro, &escenario.esperados) {
        Ok(()) => println!("\nOK: se cumplen los {} esperados", escenario.esperados.len()),
        Err(fallas) => println!("\nFALLAS: {fallas:#?}"),
    }
}
