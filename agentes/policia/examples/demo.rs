//! Demo de 5 minutos de E3 sobre el simulador del núcleo: narra, paso a paso, lo que hacen
//! Policía e Infraestructura en un escenario dorado. Guion en docs/entregables/E3/DEMO.md.
//!
//! ```text
//! cargo run -p agente-policia --example demo                 # la patrulla rodea un cierre
//! cargo run -p agente-policia --example demo -- romper       # se cierra la única entrada al destino
//! ```
use agente_infraestructura::{auditar, Infraestructura, RedVial};
use agente_policia::Policia;
use lima_contratos::{Doctrina, Evento, MapaDeLima, Mensaje, NodoId, TipoUnidad};
use lima_simulador::{verificar, Escenario, Simulador};
use std::path::PathBuf;

fn lugar(mapa: &MapaDeLima, nodo: NodoId) -> String {
    let nombre = mapa.nodos.iter().find(|n| n.id == nodo).map_or("?", |n| n.nombre.as_str());
    format!("{} ({nombre})", nodo.0)
}

fn calle(mapa: &MapaDeLima, arista: u32) -> String {
    let Some(a) = mapa.aristas.iter().find(|a| a.id.0 == arista) else { return format!("arista {arista}") };
    format!("arista {arista}, de {} a {}", lugar(mapa, a.u), lugar(mapa, a.v))
}

/// Una línea por cada hecho de la demo; `None` para lo que no se narra.
fn narrar(m: &Mensaje, mapa: &MapaDeLima, ultimo: &mut Option<(NodoId, f64, bool)>) -> Option<String> {
    match &m.evento {
        Evento::IncidenteReportado { incidente } => Some(format!(
            "INCIDENTE {} ({:?}) en el nodo {}",
            incidente.id,
            incidente.tipo,
            lugar(mapa, incidente.nodo)
        )),
        Evento::UnidadAsignada { unidad, incidente, .. } => {
            Some(format!("ASIGNACIÓN: {unidad} va al incidente {incidente}"))
        }
        Evento::OrdenCierre { arista, motivo, duracion_s, emisor } => {
            let plazo = duracion_s.map_or("sin plazo".to_string(), |d| format!("por {d} s"));
            let emisor = serde_json::to_string(emisor).unwrap_or_default().replace('"', "");
            Some(format!("ORDEN DE CIERRE de {emisor}: {} {plazo} ({motivo})", calle(mapa, arista.0)))
        }
        Evento::CalleCerrada { arista, latencia_s, confiabilidad, .. } => Some(format!(
            "Infraestructura publica CalleCerrada: {} (latencia {latencia_s} s, confiabilidad {confiabilidad})",
            calle(mapa, arista.0)
        )),
        Evento::CalleReabierta { arista } => {
            Some(format!("Infraestructura publica CalleReabierta: {}", calle(mapa, arista.0)))
        }
        Evento::UnidadEn { unidad, nodo, restante_m } => {
            let (antes, anunciada) = (ultimo.map(|(n, r, _)| (n, r)), ultimo.is_some_and(|u| u.2));
            let espera = antes == Some((*nodo, *restante_m)) && *restante_m > 0.0;
            *ultimo = Some((*nodo, *restante_m, espera));
            if espera && !anunciada {
                return Some(format!(
                    "{unidad} ESPERA en el nodo {}: faltan {restante_m:.0} m y no hay camino abierto",
                    lugar(mapa, *nodo)
                ));
            }
            let cambio = antes.map(|(n, _)| n) != Some(*nodo);
            cambio.then(|| format!("{unidad} pasa por el nodo {}; le faltan {restante_m:.0} m", lugar(mapa, *nodo)))
        }
        otro => Some(format!("{otro:?}")),
    }
}

fn main() {
    let nombre = match std::env::args().nth(1).as_deref() {
        Some("romper") => "cierre_aisla_destino_y_patrulla_espera",
        _ => "patrulla_rodea_cierre_y_reapertura",
    };
    let ruta = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("escenarios").join(format!("{nombre}.json"));
    let escenario: Escenario = serde_json::from_str(&std::fs::read_to_string(&ruta).expect("escenario")).expect("JSON");
    let mapa = MapaDeLima::desde_json(include_str!("../../../datos/mapa_ejemplo.json")).expect("mapa");
    let doctrina = Doctrina::desde_json(include_str!("../../../datos/doctrina.json")).expect("doctrina");

    let mut sim = Simulador::nuevo(&mapa, &doctrina, escenario.tick_s, escenario.duracion_s);
    sim.registrar(Box::new(Infraestructura::default()));
    sim.registrar(Box::new(Policia::con_patrullas(&escenario.unidades)));
    escenario.entradas.iter().cloned().for_each(|m| sim.inyectar(m));
    let registro = sim.ejecutar().expect("simulación");

    println!("DEMO E3 · {nombre} · {} s de simulación, tick de {} s\n", escenario.duracion_s, escenario.tick_s);
    let mut ultimo = None;
    for m in &registro {
        if let Some(linea) = narrar(m, &mapa, &mut ultimo) {
            println!("t = {:>5.1} s | {linea}", m.t);
        }
    }

    // Estado final del sistema: la red vial reconstruida solo con los eventos publicados.
    let mut red = RedVial::desde_mapa(&mapa);
    registro.iter().for_each(|m| red.aplicar(&m.evento).expect("evento del registro"));
    let cerradas: Vec<String> = red.cerradas().iter().map(|a| calle(&mapa, a.0)).collect();
    println!("\nESTADO FINAL");
    println!("  Calles cerradas: {}", if cerradas.is_empty() { "ninguna".into() } else { cerradas.join("; ") });
    for u in escenario.unidades.iter().filter(|u| u.tipo == TipoUnidad::Policia) {
        let en = |m: &&Mensaje| matches!(&m.evento, Evento::UnidadEn { unidad, .. } if *unidad == u.id);
        if let Some(Evento::UnidadEn { nodo, restante_m, .. }) = registro.iter().rev().find(en).map(|m| &m.evento) {
            println!("  {} está en el nodo {} y le faltan {restante_m:.0} m", u.id, lugar(&mapa, *nodo));
        }
    }
    let esperados = verificar(&registro, &escenario.esperados).map(|()| escenario.esperados.len());
    println!("  Esperados del escenario: {esperados:?} · Auditoría de cierres: {:?}", auditar(&registro));
}
