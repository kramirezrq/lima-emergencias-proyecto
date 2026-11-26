//! Ejecuta un dorado E6 y emite trazas JSON sin reloj de pared.
use agente_triaje::Triaje;
use lima_contratos::{Doctrina, MapaDeLima, Mensaje};
use lima_falsos::ClinicaFalsa;
use lima_simulador::{verificar, Escenario, Simulador};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    tracing_subscriber::fmt()
        .json()
        .without_time()
        .with_ansi(false)
        .with_max_level(tracing::Level::DEBUG)
        .with_writer(std::io::stderr)
        .init();
    let ruta = std::env::args().nth(1).unwrap_or_else(|| {
        format!(
            "{}/escenarios/triaje_medico_con_clinica.json",
            env!("CARGO_MANIFEST_DIR")
        )
    });
    let texto = std::fs::read_to_string(ruta)?;
    let escenario: Escenario = serde_json::from_str(&texto)?;
    let valor: serde_json::Value = serde_json::from_str(&texto)?;
    let esperadas: Vec<Mensaje> = serde_json::from_value(valor["salidas_e6"].clone())?;
    let doctrina = Doctrina::desde_json(include_str!("../../../datos/doctrina.json"))?;
    let mapa = MapaDeLima::desde_json(include_str!("../../../datos/mapa_ejemplo.json"))?;
    let mut sim = Simulador::nuevo(&mapa, &doctrina, escenario.tick_s, escenario.duracion_s);
    sim.registrar(Box::new(Triaje::default()));
    for c in &escenario.clinicas {
        sim.registrar(Box::new(ClinicaFalsa::nueva(
            &c.id,
            c.libres,
            c.derivar_a.as_deref(),
        )));
    }
    for m in &escenario.entradas {
        sim.inyectar(m.clone());
    }
    let registro = sim.ejecutar()?;
    verificar(&registro, &escenario.esperados).map_err(|e| format!("dorado incumplido: {e:?}"))?;
    let salidas: Vec<_> = registro
        .iter()
        .filter(|m| m.origen == "triaje")
        .cloned()
        .collect();
    if salidas != esperadas {
        return Err("las salidas de E6 difieren del dorado".into());
    }
    for mensaje in &registro {
        tracing::info!(t = mensaje.t, origen = %mensaje.origen,
            evento = %serde_json::to_string(&mensaje.evento)?, "registro del simulador");
    }
    println!("{}", serde_json::to_string_pretty(&registro)?);
    Ok(())
}
