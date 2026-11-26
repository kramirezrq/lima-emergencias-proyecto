//! Hito 5: si cae la central, E9 vuelve con las mismas reservas.
//! La `Instantanea` es todo el estado en datos simples (serde), sin átomos ni `Arc`:
//! el adaptador la guarda como JSON y, al volver, se restaura sobre el mismo mapa.
use crate::atencion::Estado;
use crate::error::ErrorDeClinicas;
use crate::espera::ListaDeEspera;
use crate::politica::Politica;
use crate::red::RedDeClinicas;
use crate::reservas::LibroDeReservas;
use crate::unidades::SeguimientoDeUnidades;
use lima_contratos::{CamaId, ClinicaId, Libres, MapaDeLima};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Instantanea {
    /// Capacidad de cada clínica, en el orden de la red.
    pub capacidades: Vec<(ClinicaId, Libres)>,
    /// Camas tomadas en cada clínica.
    pub tomadas: Vec<(ClinicaId, Vec<CamaId>)>,
    pub libro: LibroDeReservas,
    pub espera: ListaDeEspera,
    pub unidades: SeguimientoDeUnidades,
    pub politica: Politica,
}

impl Instantanea {
    pub fn de(estado: &Estado) -> Self {
        Self {
            capacidades: estado.red.iter().map(|c| (c.id.clone(), c.camas.capacidad())).collect(),
            tomadas: estado.red.iter().map(|c| (c.id.clone(), c.camas.tomadas())).collect(),
            libro: estado.libro.clone(),
            espera: estado.espera.clone(),
            unidades: estado.unidades.clone(),
            politica: estado.politica,
        }
    }

    /// Reconstruye el estado: misma red, mismas camas tomadas, mismas reservas.
    pub fn restaurar(self, mapa: &MapaDeLima) -> Result<Estado, ErrorDeClinicas> {
        let red = RedDeClinicas::con_camas(mapa, &self.capacidades)?;
        for (clinica, camas) in &self.tomadas {
            let manija = &red.get(clinica)?.camas;
            for cama in camas {
                if !manija.tomar_cama(cama) {
                    return Err(ErrorDeClinicas::CamaInexistente(cama.clone()));
                }
            }
        }
        let mut estado = Estado::nuevo(red, self.politica);
        estado.libro = self.libro;
        estado.espera = self.espera;
        estado.unidades = self.unidades;
        Ok(estado)
    }
}
