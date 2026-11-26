//! Ayudas compartidas por las pruebas de integración de E9.
#![allow(dead_code)]
use agente_clinicas::Clinicas;
use lima_contratos::{Agente, ClinicaId, Contexto, Doctrina, Evento, Libres, MapaDeLima, Mensaje};
use lima_falsos::TriajeFalso;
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

pub fn libres(uci: u8, emerg: u8, gen: u8) -> Libres {
    Libres { uci, emerg, gen }
}

/// Carga un escenario: `nuestro/<nombre>` de agentes/clinicas/escenarios, o `<nombre>` de los del profesor.
pub fn escenario(ruta: &str) -> Escenario {
    let base = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    let archivo = match ruta.strip_prefix("nuestro/") {
        Some(nombre) => base.join("escenarios").join(format!("{nombre}.json")),
        None => base.join("../../escenarios").join(format!("{ruta}.json")),
    };
    let texto = std::fs::read_to_string(&archivo).unwrap_or_else(|e| panic!("{}: {e}", archivo.display()));
    serde_json::from_str(&texto).unwrap_or_else(|e| panic!("{}: {e}", archivo.display()))
}

/// El E9 real configurado con las clínicas del escenario (en lugar de `ClinicaFalsa`).
pub fn e9_para(e: &Escenario) -> Clinicas {
    Clinicas::con_camas(e.clinicas.iter().map(|c| (ClinicaId::nuevo(&c.id), c.libres)).collect())
}

/// Corre el escenario en el simulador con el E9 real y el triaje falso.
pub fn correr(e: &Escenario) -> Vec<Mensaje> {
    let (mapa, doctrina) = (mapa(), doctrina());
    let mut sim = Simulador::nuevo(&mapa, &doctrina, e.tick_s, e.duracion_s);
    sim.registrar(Box::new(TriajeFalso::default()));
    sim.registrar(Box::new(e9_para(e)));
    e.entradas.iter().cloned().for_each(|m| sim.inyectar(m));
    sim.ejecutar().expect("simulación")
}

/// Banco de pruebas a mano: le pasa mensajes y ticks a un agente, sin simulador.
pub struct Banco {
    pub mapa: MapaDeLima,
    pub doctrina: Doctrina,
    pub agente: Clinicas,
}

impl Banco {
    pub fn nuevo(agente: Clinicas) -> Self {
        Self { mapa: mapa(), doctrina: doctrina(), agente }
    }

    pub fn tick(&mut self, t: f64) -> Vec<Evento> {
        let ctx = Contexto { ahora_s: t, mapa: &self.mapa, doctrina: &self.doctrina };
        self.agente.al_tick(&ctx)
    }

    pub fn enviar(&mut self, t: f64, evento: Evento) -> Vec<Evento> {
        let ctx = Contexto { ahora_s: t, mapa: &self.mapa, doctrina: &self.doctrina };
        self.agente.manejar(&Mensaje { t, origen: "prueba".into(), evento }, &ctx)
    }

    /// Pedido de cama desde JSON corto: `pedir(20.0, "AMB-01", "INC-1", "UCI", true)`.
    pub fn pedir(&mut self, t: f64, unidad: &str, incidente: &str, esp: &str, riesgo_vital: bool) -> Vec<Evento> {
        let json = format!(
            r#"{{"ev":"ReservaSolicitud","unidad":"{unidad}","incidente":"{incidente}","especialidad":"{esp}","riesgo_vital":{riesgo_vital}}}"#
        );
        self.enviar(t, serde_json::from_str(&json).expect("pedido válido"))
    }
}

pub fn nombres(eventos: &[Evento]) -> Vec<String> {
    eventos.iter().map(Evento::nombre).collect()
}
