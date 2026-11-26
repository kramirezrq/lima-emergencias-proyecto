use crate::ids::*;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Tipo { Incendio, Accidente, Medico, FugaGas, Rescate, Robo, Rina }

impl Tipo {
    pub const TODOS: [Tipo; 7] = [
        Tipo::Incendio, Tipo::Accidente, Tipo::Medico, Tipo::FugaGas,
        Tipo::Rescate, Tipo::Robo, Tipo::Rina,
    ];
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum TipoUnidad { Ambulancia, Bomberos, Policia, Serenazgo }

/// NTS 051-MINSA: tipos de ambulancia.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
pub enum TipoAmbulancia { I, II, III }

/// NTS 042-MINSA: prioridades de triaje de emergencia.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
pub enum Triaje { I, II, III, IV }

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
pub enum Especialidad {
    #[serde(rename = "UCI")] Uci,
    #[serde(rename = "EMERG")] Emerg,
    #[serde(rename = "GEN")] Gen,
}

/// Camas libres por especialidad.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Libres {
    #[serde(rename = "UCI")] pub uci: u8,
    #[serde(rename = "EMERG")] pub emerg: u8,
    #[serde(rename = "GEN")] pub gen: u8,
}

impl Libres {
    pub fn de(&self, e: Especialidad) -> u8 {
        match e { Especialidad::Uci => self.uci, Especialidad::Emerg => self.emerg, Especialidad::Gen => self.gen }
    }

    /// Resta una cama; false si no había.
    pub fn tomar(&mut self, e: Especialidad) -> bool {
        let campo = match e { Especialidad::Uci => &mut self.uci, Especialidad::Emerg => &mut self.emerg, Especialidad::Gen => &mut self.gen };
        if *campo == 0 { return false; }
        *campo -= 1;
        true
    }
}

/// Unidades pedidas por tipo. Vocabulario único: ambulancia, bomberos, policia, serenazgo.
pub type Demanda = BTreeMap<TipoUnidad, u8>;

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Incidente {
    pub id: IncidenteId,
    pub tipo: Tipo,
    pub nodo: NodoId,
    pub distrito: String,
    /// 1 a 5.
    pub gravedad: u8,
    /// Escala oficial de emergencia, 1 a 3 en el simulador (DS 048-2011-PCM, art. 43.2).
    pub nivel_emergencia: u8,
    #[serde(default)] pub codigo_incendio: Option<u8>,
    #[serde(default)] pub triaje: Option<Triaje>,
    #[serde(default)] pub heridos: u8,
    /// La completa E5 con la doctrina; la admisión la deja vacía.
    #[serde(default)] pub demanda: Demanda,
}

/// Lo que extrae el LLM de E8: aún sin validar contra el mapa.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct IncidenteBorrador {
    pub tipo: Tipo,
    pub via: String,
    pub nodo: Option<NodoId>,
    pub gravedad: u8,
    pub nivel_emergencia: u8,
    #[serde(default)] pub heridos: u8,
}

/// Qué dice un mensaje de radio de una unidad. Lo clasifica el LLM de E10.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
pub enum CategoriaRadio { Averia, CalleBloqueada, EnEscena, Disponible, Peligro, Otro }

/// Lo que devuelve el LLM de E10: aún sin resolver el lugar contra el mapa ni aplicar la confianza mínima.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ReporteBorrador {
    pub categoria: CategoriaRadio,
    /// Calle o lugar tal como lo dijo la unidad; E10 lo resuelve a `NodoId` con el mapa.
    #[serde(default)] pub lugar: Option<String>,
    pub detalle: String,
    /// 0 a 1.
    pub confianza: f32,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Unidad {
    pub id: UnidadId,
    pub tipo: TipoUnidad,
    pub nodo: NodoId,
    pub distrito: String,
    #[serde(default)] pub tipo_ambulancia: Option<TipoAmbulancia>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Asignacion {
    pub unidad: UnidadId,
    pub incidente: IncidenteId,
    #[serde(default)] pub tipo_ambulancia: Option<TipoAmbulancia>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Faltante {
    pub incidente: IncidenteId,
    pub tipo: TipoUnidad,
    pub faltan: u8,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Plan {
    pub plan_id: PlanId,
    pub asignaciones: Vec<Asignacion>,
    pub flujo: u32,
    pub demanda_total: u32,
    #[serde(default)] pub deficit: Vec<Faltante>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Ruta {
    pub nodos: Vec<NodoId>,
    pub costo_s: f64,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Patrulla {
    pub unidad: UnidadId,
    pub nodo: NodoId,
}
