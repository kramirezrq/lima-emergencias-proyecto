//! Demostracion del E10: corre sus dos escenarios y muestra lo que publica el agente.
//!
//!     cargo run -p agente-enlace-de-campo --example demo
//!
//! Con la variable RADIO_API_KEY definida usa el servicio real para interpretar la radio;
//! sin ella usa las respuestas grabadas del repo.
use agente_enlace_de_campo::EnlaceDeCampo;
use lima_adaptadores_voz_y_modelo::Servicio;
use lima_contratos::{Agente, Doctrina, MapaDeLima};
use lima_falsos::{InterpreteGrabado, UnidadFalsa};
use lima_simulador::{Escenario, Simulador};

/// Mapa de ejemplo del curso.
const MAPA: &str = include_str!("../../../datos/mapa_ejemplo.json");
/// Doctrina del curso: umbrales de silencio, espera, reintentos y confianza.
const DOCTRINA: &str = include_str!("../../../datos/doctrina.json");
/// Respuestas grabadas del modelo, para correr la demo sin servicio externo.
const GRABADA: &str = include_str!("../../../datos/radio_grabada.json");
/// Los dos escenarios del E10 que recorre la demo.
const ESCENARIOS: [&str; 2] = [
    include_str!("../../../escenarios/ambulancia_sin_senal_en_tunel.json"),
    include_str!("../../../escenarios/radio_averia_y_orden_embebida.json"),
];
/// Lo que publica este agente.
const DE_E10: [&str; 6] = [
    "UnidadSinSenal", "SenalRecuperada", "OrdenConfirmada", "OrdenSinRespuesta", "ReporteDeCampo", "UnidadAveriada",
];

/// Crea un Enlace con el servicio real o con respuestas grabadas segun la configuracion.
fn enlace() -> Result<(EnlaceDeCampo, &'static str), Box<dyn std::error::Error>> {
    Ok(match Servicio::desde_entorno() {
        Ok(servicio) => (EnlaceDeCampo::con_interprete(servicio), "servicio real"),
        Err(_) => (EnlaceDeCampo::con_interprete(InterpreteGrabado::desde_json(GRABADA)?), "respuestas grabadas"),
    })
}

/// Corre cada escenario en el simulador y muestra lo que publica el E10.
fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mapa = MapaDeLima::desde_json(MAPA)?;
    let doctrina = Doctrina::desde_json(DOCTRINA)?;
    for json in ESCENARIOS {
        let e: Escenario = serde_json::from_str(json)?;
        let (agente, modo) = enlace()?;
        println!("== {} (radio interpretada con {modo})", e.nombre);
        let mut sim = Simulador::nuevo(&mapa, &doctrina, e.tick_s, e.duracion_s);
        sim.registrar(Box::new(agente));
        for u in &e.unidades {
            let silencio =
                e.fallas.iter().find(|f| f.tipo == "silencio_gps" && f.unidad.as_deref() == Some(u.id.0.as_str()));
            let unidad = UnidadFalsa::nueva(&u.id.0, u.nodo.0);
            let unidad: Box<dyn Agente> = match silencio {
                Some(f) => Box::new(unidad.calla_entre(f.t, f.hasta_s.unwrap_or(f64::MAX))),
                None => Box::new(unidad),
            };
            sim.registrar(unidad);
        }
        e.entradas.iter().cloned().for_each(|m| sim.inyectar(m));
        let registro = sim.ejecutar().map_err(|error| format!("{error:?}"))?;
        for m in registro.iter().filter(|m| DE_E10.contains(&m.evento.nombre().as_str())) {
            println!("  t={:>5.1}  {}", m.t, serde_json::to_string(&m.evento)?);
        }
    }
    Ok(())
}
