//! Demo del Despachador real con entradas de un escenario del profesor, sin red ni claves.
use agente_despachador::Despachador;
use lima_contratos::{Doctrina, MapaDeLima};
use lima_simulador::{verificar, Escenario, Simulador};
fn main() -> Result<(), Box<dyn std::error::Error>> {
    let ruta = std::env::args()
        .nth(1)
        .unwrap_or_else(|| "escenarios/plan_rechazado_repropone.json".into());
    let escenario: Escenario = serde_json::from_str(&std::fs::read_to_string(ruta)?)?;
    let mapa = MapaDeLima::desde_json(include_str!("../../../datos/mapa_ejemplo.json"))?;
    let doctrina = Doctrina::desde_json(include_str!("../../../datos/doctrina.json"))?;
    let mut sim = Simulador::nuevo(&mapa, &doctrina, escenario.tick_s, escenario.duracion_s);
    sim.registrar(Box::new(Despachador::nuevo(escenario.unidades)?));
    for entrada in escenario.entradas {
        sim.inyectar(entrada);
    }
    let registro = sim.ejecutar()?;
    for mensaje in &registro {
        println!("{}", serde_json::to_string(mensaje)?);
    }
    if let Err(fallas) = verificar(&registro, &escenario.esperados) {
        return Err(std::io::Error::other(fallas.join("; ")).into());
    }
    eprintln!(
        "Escenario {}: {} mensajes, esperados verificados",
        escenario.nombre,
        registro.len()
    );
    Ok(())
}
