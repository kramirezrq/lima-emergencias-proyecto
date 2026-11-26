//! Los 15 escenarios dorados de `escenarios/`, incluidos en el binario.

use crate::error::ErrorDeAguila;
use lima_contratos::Evento;
use lima_simulador::Escenario;
use serde::Serialize;

macro_rules! incluidos {
    ($($nombre:literal),* $(,)?) => {
        &[$(($nombre, include_str!(concat!("../../../escenarios/", $nombre, ".json")))),*]
    };
}

/// Nombre y JSON de cada escenario. Una prueba exige que coincida con la carpeta `escenarios/`.
pub const INCLUIDOS: &[(&str, &str)] = incluidos!(
    "ambulancia_sin_senal_en_tunel",
    "calle_cerrada_y_reapertura",
    "cola_mayor_que_flota",
    "cruce_de_distrito_por_urgencia",
    "cuatro_ambulancias_cuatro_emergencias",
    "destino_inalcanzable",
    "destino_sin_camas_deriva",
    "incendio_codigo_3_deficit",
    "incendio_con_heridos",
    "lider_cae_sin_perder_incidentes",
    "particion_3_2",
    "plan_rechazado_repropone",
    "radio_averia_y_orden_embebida",
    "rina_notifica_pnp",
    "unidad_averiada_reasigna",
);

/// Lo que la pantalla de escenarios muestra de cada uno.
#[derive(Debug, Clone, Serialize)]
pub struct FichaDeEscenario {
    pub nombre: String,
    pub requiere: Vec<String>,
    /// Con `requiere` vacío lo cumplen los falsos del Hito 0.
    pub ejecutable: bool,
    pub duracion_s: f64,
    pub incidentes: usize,
    pub unidades: usize,
}

pub struct Catalogo {
    escenarios: Vec<Escenario>,
}

impl Catalogo {
    pub fn incluido() -> Result<Self, ErrorDeAguila> {
        let escenarios = INCLUIDOS
            .iter()
            .map(|(nombre, json)| {
                serde_json::from_str(json)
                    .map_err(|fuente| ErrorDeAguila::EscenarioInvalido { nombre: (*nombre).into(), fuente })
            })
            .collect::<Result<_, _>>()?;
        Ok(Self { escenarios })
    }

    pub fn fichas(&self) -> Vec<FichaDeEscenario> {
        self.escenarios.iter().map(ficha).collect()
    }

    pub fn buscar(&self, nombre: &str) -> Result<&Escenario, ErrorDeAguila> {
        self.escenarios
            .iter()
            .find(|e| e.nombre == nombre)
            .ok_or_else(|| ErrorDeAguila::EscenarioDesconocido(nombre.into()))
    }

    /// Como `buscar`, pero exige que los falsos basten para correrlo.
    pub fn ejecutable(&self, nombre: &str) -> Result<&Escenario, ErrorDeAguila> {
        let escenario = self.buscar(nombre)?;
        if !escenario.requiere.is_empty() {
            return Err(ErrorDeAguila::NoEjecutable { nombre: nombre.into(), requiere: escenario.requiere.clone() });
        }
        Ok(escenario)
    }
}

fn ficha(e: &Escenario) -> FichaDeEscenario {
    let incidentes = e.entradas.iter().filter(|m| matches!(m.evento, Evento::IncidenteReportado { .. })).count();
    FichaDeEscenario {
        nombre: e.nombre.clone(),
        requiere: e.requiere.clone(),
        ejecutable: e.requiere.is_empty(),
        duracion_s: e.duracion_s,
        incidentes,
        unidades: e.unidades.len(),
    }
}
