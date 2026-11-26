//! Ejecución local con E9 simulado y médico regulador simulado.
//! Lee un escenario dorado: `cargo run -p agente-ambulancia --example demo -- <escenario.json>`.
use agente_ambulancia::Ambulancia;
use lima_contratos::*;
use lima_falsos::ClinicaFalsa;
use lima_simulador::Escenario;
use std::collections::VecDeque;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    tracing_subscriber::fmt()
        .with_ansi(false)
        .without_time()
        .init();
    let ruta = std::env::args()
        .nth(1)
        .ok_or("indica el JSON de escenario")?;
    let escenario: Escenario = serde_json::from_str(&std::fs::read_to_string(ruta)?)?;
    let mapa = MapaDeLima::desde_json(include_str!("../../../datos/mapa_ejemplo.json"))?;
    let doctrina = Doctrina::desde_json(include_str!("../../../datos/doctrina.json"))?;
    let unidad = escenario
        .unidades
        .first()
        .ok_or("el escenario no tiene unidades")?;
    let mut a = Ambulancia::nueva(&unidad.id.0, unidad.nodo);
    let mut clinicas: Vec<ClinicaFalsa> = escenario
        .clinicas
        .iter()
        .map(|c| ClinicaFalsa::nueva(&c.id, c.libres, c.derivar_a.as_deref()))
        .collect();
    for tick in 0..=(escenario.duracion_s / escenario.tick_s) as u32 {
        let ctx = Contexto {
            ahora_s: tick as f64 * escenario.tick_s,
            mapa: &mapa,
            doctrina: &doctrina,
        };
        let mut cola: VecDeque<Evento> = escenario
            .entradas
            .iter()
            .filter(|m| m.t == ctx.ahora_s)
            .map(|m| m.evento.clone())
            .collect();
        cola.extend(a.al_tick(&ctx));
        while let Some(evento) = cola.pop_front() {
            let mensaje = Mensaje {
                t: ctx.ahora_s,
                origen: "demo".into(),
                evento,
            };
            println!("{}", serde_json::to_string(&mensaje)?);
            if let Evento::CamaReservada { clinica, .. } = &mensaje.evento {
                a.confirmar_destino(clinica.clone()); // Médico simulado acepta E9.
            }
            if a.escucha(&mensaje.evento) {
                cola.extend(a.manejar(&mensaje, &ctx));
            }
            for clinica in clinicas.iter_mut().filter(|c| c.escucha(&mensaje.evento)) {
                cola.extend(clinica.manejar(&mensaje, &ctx));
            }
        }
    }
    Ok(())
}
