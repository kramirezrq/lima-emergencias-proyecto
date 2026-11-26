use crate::dominio::Libres;
use crate::error::ErrorDeContrato;
use crate::ids::*;
use serde::{Deserialize, Serialize};
use std::collections::{HashMap, HashSet};

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Nodo { pub id: NodoId, pub lat: f64, pub lon: f64, #[serde(default)] pub nombre: String }

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Arista {
    pub id: AristaId,
    pub u: NodoId,
    pub v: NodoId,
    pub largo_m: f64,
    pub vel_kmh: f64,
    pub abierta: bool,
}

impl Arista {
    /// Tiempo de recorrido en segundos.
    pub fn costo_s(&self) -> f64 { self.largo_m / (self.vel_kmh * 1000.0 / 3600.0) }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Zona { pub id: ZonaId, pub nodo: NodoId, pub distrito: String }

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Clinica { pub id: ClinicaId, pub nombre: String, pub nodo: NodoId, pub camas: Libres }

/// Datos del mapa tal como los entrega el profesor. La conversión a `petgraph` la hace cada equipo en su adaptador.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct MapaDeLima {
    pub nodos: Vec<Nodo>,
    pub aristas: Vec<Arista>,
    pub zonas: Vec<Zona>,
    pub clinicas: Vec<Clinica>,
}

impl MapaDeLima {
    pub fn desde_json(texto: &str) -> Result<Self, ErrorDeContrato> {
        let mapa: Self = serde_json::from_str(texto)?;
        mapa.validar()?;
        Ok(mapa)
    }

    /// Toda arista, zona y clínica debe apuntar a un nodo que existe.
    pub fn validar(&self) -> Result<(), ErrorDeContrato> {
        let nodos: HashSet<NodoId> = self.nodos.iter().map(|n| n.id).collect();
        let existe = |n: &NodoId| nodos.contains(n);
        if let Some(a) = self.aristas.iter().find(|a| !existe(&a.u) || !existe(&a.v)) {
            return Err(ErrorDeContrato::MapaInconsistente(format!("arista {} con nodo inexistente", a.id.0)));
        }
        if let Some(z) = self.zonas.iter().find(|z| !existe(&z.nodo)) {
            return Err(ErrorDeContrato::MapaInconsistente(format!("zona {} con nodo inexistente", z.id.0)));
        }
        if let Some(c) = self.clinicas.iter().find(|c| !existe(&c.nodo)) {
            return Err(ErrorDeContrato::MapaInconsistente(format!("clínica {} con nodo inexistente", c.id)));
        }
        self.validar_ids_unicos()?;
        self.validar_conexo()
    }

    fn validar_ids_unicos(&self) -> Result<(), ErrorDeContrato> {
        let mut nodos = HashSet::new();
        if let Some(n) = self.nodos.iter().find(|n| !nodos.insert(n.id)) {
            return Err(ErrorDeContrato::MapaInconsistente(format!("nodo {} repetido", n.id.0)));
        }
        let mut aristas = HashSet::new();
        if let Some(a) = self.aristas.iter().find(|a| !aristas.insert(a.id)) {
            return Err(ErrorDeContrato::MapaInconsistente(format!("arista {} repetida", a.id.0)));
        }
        Ok(())
    }

    /// El mapa debe ser un solo componente, contando todas las aristas aunque estén cerradas.
    fn validar_conexo(&self) -> Result<(), ErrorDeContrato> {
        let Some(primero) = self.nodos.first() else { return Ok(()) };
        let mut vecinos: HashMap<NodoId, Vec<NodoId>> = HashMap::new();
        for a in &self.aristas {
            vecinos.entry(a.u).or_default().push(a.v);
            vecinos.entry(a.v).or_default().push(a.u);
        }
        let mut vistos = HashSet::from([primero.id]);
        let mut pendientes = vec![primero.id];
        while let Some(n) = pendientes.pop() {
            for &m in vecinos.get(&n).into_iter().flatten() {
                if vistos.insert(m) { pendientes.push(m); }
            }
        }
        match self.nodos.iter().find(|n| !vistos.contains(&n.id)) {
            Some(n) => Err(ErrorDeContrato::MapaInconsistente(format!("nodo {} desconectado", n.id.0))),
            None => Ok(()),
        }
    }
}

#[cfg(test)]
mod pruebas {
    use super::*;

    fn ejemplo() -> MapaDeLima {
        MapaDeLima::desde_json(include_str!("../../datos/mapa_ejemplo.json")).unwrap()
    }

    #[test]
    fn el_mapa_de_ejemplo_es_conexo() {
        assert!(ejemplo().validar().is_ok());
    }

    #[test]
    fn un_nodo_repetido_se_rechaza() {
        let mut m = ejemplo();
        m.nodos.push(m.nodos[0].clone());
        assert!(matches!(m.validar(), Err(ErrorDeContrato::MapaInconsistente(_))));
    }

    #[test]
    fn un_nodo_sin_aristas_se_rechaza() {
        let mut m = ejemplo();
        let mut suelto = m.nodos[0].clone();
        suelto.id = NodoId(9999);
        m.nodos.push(suelto);
        assert!(matches!(m.validar(), Err(ErrorDeContrato::MapaInconsistente(_))));
    }
}
