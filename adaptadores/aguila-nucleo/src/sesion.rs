//! Una sesión de Águila: el escenario cargado y su reproductor.

use crate::comando::{Comandante, Decision, ErrorDeComando, PuertoComandante};
use crate::datos::Datos;
use crate::error::ErrorDeAguila;
use crate::escenarios::Catalogo;
use crate::reproductor::{correr, Reproductor};
use lima_contratos::doctrina::Reglas;
use lima_contratos::{Libres, MapaDeLima, Mensaje, NodoId, TipoAmbulancia, TipoUnidad};
use lima_simulador::Escenario;
use serde::Serialize;
use std::collections::BTreeMap;

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct UnidadEnMapa {
    pub id: String,
    pub tipo: TipoUnidad,
    pub tipo_ambulancia: Option<TipoAmbulancia>,
    pub distrito: String,
    pub nodo: u32,
    pub lon_lat: Option<[f64; 2]>,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct ClinicaEnMapa {
    pub id: String,
    pub nombre: String,
    pub libres: Libres,
    pub derivar_a: Option<String>,
    pub lon_lat: Option<[f64; 2]>,
}

/// Lo que la interfaz necesita para dibujar el escenario antes del primer evento.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct ResumenDeEscenario {
    pub nombre: String,
    pub semilla: u64,
    pub tick_s: f64,
    pub duracion_s: f64,
    pub mensajes: usize,
    pub unidades: Vec<UnidadEnMapa>,
    pub clinicas: Vec<ClinicaEnMapa>,
    /// [lon, lat] de cada nodo del mapa del escenario, para ubicar incidentes y `UnidadEn`.
    pub nodos: BTreeMap<u32, [f64; 2]>,
    /// Extremos [u, v] de cada arista del mapa del escenario, para dibujar `CalleCerrada`.
    pub aristas: BTreeMap<u32, [u32; 2]>,
}

pub struct Sesion {
    pub escenario: Escenario,
    pub reproductor: Reproductor,
    reglas: Reglas,
}

impl Sesion {
    pub fn cargar(catalogo: &Catalogo, datos: &Datos, nombre: &str) -> Result<Self, ErrorDeAguila> {
        let escenario = catalogo.ejecutable(nombre)?.clone();
        let registro = correr(&escenario, datos)?;
        let reproductor = Reproductor::nuevo(registro, escenario.duracion_s);
        Ok(Self { escenario, reproductor, reglas: datos.doctrina.reglas.clone() })
    }

    pub fn resumen(&self, mapa: &MapaDeLima) -> ResumenDeEscenario {
        resumen_de(&self.escenario, mapa, self.reproductor.registro().len())
    }
}

/// En el Hito 0 la sesión solo reproduce: valida la decisión y avisa que el plan en vivo llega en H1.
impl PuertoComandante for Sesion {
    fn decidir(&mut self, decision: Decision) -> Result<Mensaje, ErrorDeComando> {
        let ahora_s = self.reproductor.reloj().t;
        let mut comandante =
            Comandante { reglas: &self.reglas, registro: self.reproductor.emitidos(), ahora_s };
        comandante.decidir(decision)?;
        Err(ErrorDeComando::PlanEnVivoDesdeH1)
    }
}

pub(crate) fn resumen_de(escenario: &Escenario, mapa: &MapaDeLima, mensajes: usize) -> ResumenDeEscenario {
    let nodos: BTreeMap<u32, [f64; 2]> = mapa.nodos.iter().map(|n| (n.id.0, [n.lon, n.lat])).collect();
    let lugar = |n: NodoId| nodos.get(&n.0).copied();
    let unidades = escenario.unidades.iter().map(|u| UnidadEnMapa {
        id: u.id.0.clone(),
        tipo: u.tipo,
        tipo_ambulancia: u.tipo_ambulancia,
        distrito: u.distrito.clone(),
        nodo: u.nodo.0,
        lon_lat: lugar(u.nodo),
    });
    let clinicas = escenario.clinicas.iter().map(|c| {
        let en_mapa = mapa.clinicas.iter().find(|m| m.id.0 == c.id);
        ClinicaEnMapa {
            id: c.id.clone(),
            nombre: en_mapa.map_or_else(|| c.id.clone(), |m| m.nombre.clone()),
            libres: c.libres,
            derivar_a: c.derivar_a.clone(),
            lon_lat: en_mapa.and_then(|m| lugar(m.nodo)),
        }
    });
    ResumenDeEscenario {
        nombre: escenario.nombre.clone(),
        semilla: escenario.semilla,
        tick_s: escenario.tick_s,
        duracion_s: escenario.duracion_s,
        mensajes,
        unidades: unidades.collect(),
        clinicas: clinicas.collect(),
        nodos,
        aristas: mapa.aristas.iter().map(|a| (a.id.0, [a.u.0, a.v.0])).collect(),
    }
}
