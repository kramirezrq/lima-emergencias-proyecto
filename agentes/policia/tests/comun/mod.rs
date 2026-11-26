//! Ayudas compartidas por las pruebas de integración de E3 (Policía + Infraestructura).
#![allow(dead_code)]
pub mod dobles;
mod mapas;
#[allow(unused_imports)]
pub use mapas::mapa_con_atajo;

use agente_infraestructura::Infraestructura;
use agente_policia::Policia;
use lima_contratos::{
    Agente, AristaId, Contexto, Doctrina, Emisor, Evento, IncidenteId, MapaDeLima, Mensaje, NodoId,
};
use lima_contratos::{TipoUnidad, Unidad, UnidadId};
use lima_simulador::{Escenario, Simulador};
use std::path::PathBuf;

pub fn mapa() -> MapaDeLima {
    MapaDeLima::desde_json(include_str!("../../../../datos/mapa_ejemplo.json")).expect("mapa de ejemplo")
}

pub fn mapa_surco() -> MapaDeLima {
    MapaDeLima::desde_json(include_str!("../../../../datos/mapa_surco.json")).expect("mapa de Surco")
}

pub fn doctrina() -> Doctrina {
    Doctrina::desde_json(include_str!("../../../../datos/doctrina.json")).expect("doctrina")
}

/// Carga un escenario: `nuestro/<nombre>` de agentes/policia/escenarios, o `<nombre>` de los del profesor.
pub fn escenario(ruta: &str) -> Escenario {
    let base = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    let archivo = match ruta.strip_prefix("nuestro/") {
        Some(nombre) => base.join("escenarios").join(format!("{nombre}.json")),
        None => base.join("../../escenarios").join(format!("{ruta}.json")),
    };
    let texto = std::fs::read_to_string(&archivo).unwrap_or_else(|e| panic!("{}: {e}", archivo.display()));
    serde_json::from_str(&texto).unwrap_or_else(|e| panic!("{}: {e}", archivo.display()))
}

/// Los agentes que corren un escenario: los dos reales de E3 y, si el escenario pide agentes
/// de otros equipos, sus dobles de prueba (nunca los agentes reales de E1, E5 ni E8).
pub fn agentes_para(e: &Escenario) -> Vec<Box<dyn Agente + Send>> {
    let mut agentes: Vec<Box<dyn Agente + Send>> =
        vec![Box::new(Infraestructura::default()), Box::new(Policia::con_patrullas(&e.unidades))];
    if e.requiere.iter().any(|r| r == "despachador") {
        agentes.push(Box::new(dobles::DespachadorDePrueba::nuevo(&e.unidades)));
    }
    if e.requiere.iter().any(|r| r == "ambulancia") {
        agentes.push(Box::new(dobles::AmbulanciaDePrueba::nueva(&e.unidades)));
    }
    agentes
}

/// Corre el escenario en el simulador del núcleo con los agentes reales de E3.
pub fn correr(e: &Escenario) -> Vec<Mensaje> {
    let (mapa, doctrina) = (mapa(), doctrina());
    let mut sim = Simulador::nuevo(&mapa, &doctrina, e.tick_s, e.duracion_s);
    for agente in agentes_para(e) {
        sim.registrar(agente);
    }
    e.entradas.iter().cloned().for_each(|m| sim.inyectar(m));
    sim.ejecutar().expect("simulación")
}

pub fn patrulla(id: &str, nodo: u32) -> Unidad {
    Unidad {
        id: UnidadId::nuevo(id),
        tipo: TipoUnidad::Policia,
        nodo: NodoId(nodo),
        distrito: "Surco".into(),
        tipo_ambulancia: None,
    }
}

pub fn robo(id: &str, nodo: u32) -> Evento {
    let json = format!(
        r#"{{"ev":"IncidenteReportado","id":"{id}","tipo":"robo","nodo":{nodo},"distrito":"Surco","gravedad":3,"nivel_emergencia":1}}"#
    );
    serde_json::from_str(&json).expect("incidente válido")
}

pub fn asignada(unidad: &str, incidente: &str) -> Evento {
    let (unidad, incidente) = (UnidadId::nuevo(unidad), IncidenteId::nuevo(incidente));
    Evento::UnidadAsignada { unidad, incidente, plan_id: None, destino: None, tipo_ambulancia: None }
}

pub fn cerrada(arista: u32) -> Evento {
    let (motivo, emisor) = ("prueba".to_string(), Emisor::Mml);
    Evento::CalleCerrada { arista: AristaId(arista), motivo, emisor, latencia_s: 45.0, confiabilidad: 0.9 }
}

pub fn reabierta(arista: u32) -> Evento {
    Evento::CalleReabierta { arista: AristaId(arista) }
}

/// Banco de pruebas a mano para Policía: mensajes y ticks sin simulador.
pub struct Banco {
    pub mapa: MapaDeLima,
    pub doctrina: Doctrina,
    pub agente: Policia,
}

impl Banco {
    pub fn nuevo(mapa: MapaDeLima, agente: Policia) -> Self {
        Self { mapa, doctrina: doctrina(), agente }
    }

    pub fn enviar(&mut self, t: f64, evento: Evento) -> Vec<Evento> {
        let ctx = Contexto { ahora_s: t, mapa: &self.mapa, doctrina: &self.doctrina };
        self.agente.manejar(&Mensaje { t, origen: "prueba".into(), evento }, &ctx)
    }

    pub fn tick(&mut self, t: f64) -> Vec<Evento> {
        let ctx = Contexto { ahora_s: t, mapa: &self.mapa, doctrina: &self.doctrina };
        self.agente.al_tick(&ctx)
    }

    /// Nodo y metros restantes que reporta la patrulla en el tick `t`.
    pub fn posicion(&mut self, t: f64, unidad: &str) -> (u32, f64) {
        let eventos = self.tick(t);
        let de_la_unidad = eventos.iter().find_map(|e| match e {
            Evento::UnidadEn { unidad: u, nodo, restante_m } if u.0 == unidad => Some((nodo.0, *restante_m)),
            _ => None,
        });
        de_la_unidad.unwrap_or_else(|| panic!("{unidad} no reportó posición en t = {t}"))
    }

    pub fn ajustar_peso(&mut self, t: f64, arista: u32, factor: f64) {
        let ctx = Contexto { ahora_s: t, mapa: &self.mapa, doctrina: &self.doctrina };
        self.agente.ajustar_peso(AristaId(arista), factor, &ctx).expect("factor válido");
    }
}

/// Nodos por los que `unidad` reportó pasar, sin repetir consecutivos.
pub fn nodos_visitados(registro: &[Mensaje], unidad: &str) -> Vec<u32> {
    let mut nodos = Vec::new();
    for m in registro {
        let Evento::UnidadEn { unidad: u, nodo, .. } = &m.evento else { continue };
        if u.0 == unidad && nodos.last() != Some(&nodo.0) {
            nodos.push(nodo.0);
        }
    }
    nodos
}

pub mod replicacion;
