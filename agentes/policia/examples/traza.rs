//! Corre un escenario dorado en el simulador del núcleo con los dos agentes reales de E3 y
//! muestra la traza de `tracing`, los eventos del registro y si se cumplen los esperados.
//!
//! ```text
//! cargo run -p agente-policia --example traza
//! cargo run -p agente-policia --example traza -- cierre_aisla_destino_y_patrulla_espera
//! $env:RUST_LOG = "agente_policia=debug,agente_infraestructura=debug"   # también cada UnidadEn
//! ```
use agente_infraestructura::{auditar, Infraestructura};
use agente_policia::Policia;
use lima_contratos::{Doctrina, Evento, MapaDeLima};
use lima_simulador::{verificar, Escenario, Simulador};
use std::path::PathBuf;
use tracing_subscriber::EnvFilter;

const FILTRO: &str = "agente_policia=info,agente_infraestructura=info";

fn main() {
    tracing_subscriber::fmt()
        .with_env_filter(EnvFilter::try_from_default_env().unwrap_or_else(|_| EnvFilter::new(FILTRO)))
        .with_ansi(false)
        .without_time()
        .with_writer(std::io::stdout)
        .init();
    let nombre = std::env::args().nth(1).unwrap_or_else(|| "patrulla_rodea_cierre_y_reapertura".into());
    let ruta = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("escenarios").join(format!("{nombre}.json"));
    let escenario: Escenario = serde_json::from_str(&std::fs::read_to_string(&ruta).expect("escenario")).expect("JSON");
    let mapa = MapaDeLima::desde_json(include_str!("../../../datos/mapa_ejemplo.json")).expect("mapa");
    let doctrina = Doctrina::desde_json(include_str!("../../../datos/doctrina.json")).expect("doctrina");

    println!("== Traza de {nombre} (tracing) ==");
    let mut sim = Simulador::nuevo(&mapa, &doctrina, escenario.tick_s, escenario.duracion_s);
    sim.registrar(Box::new(Infraestructura::default()));
    sim.registrar(Box::new(Policia::con_patrullas(&escenario.unidades)));
    escenario.entradas.iter().cloned().for_each(|m| sim.inyectar(m));
    let registro = sim.ejecutar().expect("simulación");

    println!("\n== Eventos de {nombre} (registro del simulador) ==");
    let mut anterior = None;
    for m in &registro {
        // Un UnidadEn idéntico al anterior (patrulla quieta) no se repite en pantalla.
        let quieta = matches!(&m.evento, Evento::UnidadEn { .. }) && anterior.as_ref() == Some(&m.evento);
        if !quieta {
            println!("{:>6.1} s  {:<15} {}", m.t, m.origen, serde_json::to_string(&m.evento).expect("evento"));
        }
        anterior = Some(m.evento.clone());
    }
    match verificar(&registro, &escenario.esperados) {
        Ok(()) => println!("\nOK: se cumplen los {} esperados", escenario.esperados.len()),
        Err(fallas) => println!("\nFALLAS: {fallas:#?}"),
    }
    println!("Auditoría de cierres: {:?}", auditar(&registro));
}
