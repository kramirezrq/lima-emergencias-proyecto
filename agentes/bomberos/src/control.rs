use crate::ErrorBomberos;
use lima_contratos::*;
use std::collections::{BTreeMap, BTreeSet};

pub(crate) struct EstadoUnidad {
    pub unidad: Unidad,
    pub disponible: bool,
    pub incidente: Option<IncidenteId>,
}

#[derive(Default)]
pub(crate) struct ControlFlota {
    pub planes: BTreeMap<UnidadId, PlanId>,
    pub invalidos: BTreeSet<PlanId>,
    pub revision_averia: bool,
    pub unidades: BTreeMap<UnidadId, EstadoUnidad>,
    pub incidentes: BTreeMap<IncidenteId, Incidente>,
    pub activas: BTreeSet<IncidenteId>,
    pub atendidas: BTreeSet<(UnidadId, IncidenteId)>,
    pub reportadas: BTreeSet<IncidenteId>,
}

/// Estado real del modelo, sin confundir libres con asignadas.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct EstadoFlota {
    pub libres: Vec<UnidadId>,
    pub ocupadas: Vec<(UnidadId, IncidenteId)>,
    pub indisponibles: Vec<UnidadId>,
}

impl ControlFlota {
    pub fn cerrar_lote(&mut self, incidente: &IncidenteId) -> Result<(), ErrorBomberos> {
        if !self.incidentes.contains_key(incidente) {
            return Err(ErrorBomberos::IncidenteDesconocido(incidente.0.clone()));
        }
        self.activas.insert(incidente.clone());
        Ok(())
    }

    pub fn asignadas(&self, incidente: &IncidenteId) -> usize {
        self.unidades
            .iter()
            .filter(|(_, u)| u.unidad.tipo == TipoUnidad::Bomberos)
            .filter(|(id, u)| {
                self.atendidas.contains(&((*id).clone(), incidente.clone()))
                    || (u.disponible && u.incidente.as_ref() == Some(incidente))
            })
            .count()
    }

    pub fn reservar(
        &mut self,
        id: &UnidadId,
        incidente: &IncidenteId,
        pedidas: u8,
    ) -> Result<bool, ErrorBomberos> {
        let unidad = self.unidades.get(id).ok_or_else(|| ErrorBomberos::UnidadDesconocida(id.0.clone()))?;
        if self.atendidas.contains(&(id.clone(), incidente.clone()))
            || unidad.incidente.as_ref() == Some(incidente)
        {
            return Ok(false);
        }
        if !unidad.disponible {
            return Err(ErrorBomberos::UnidadIndisponible(id.0.clone()));
        }
        if unidad.incidente.is_some() {
            return Err(ErrorBomberos::UnidadOcupada(id.0.clone()));
        }
        if self.asignadas(incidente) >= usize::from(pedidas) {
            return Err(ErrorBomberos::DemandaCompleta);
        }
        if let Some(unidad) = self.unidades.get_mut(id) {
            unidad.incidente = Some(incidente.clone());
        }
        Ok(true)
    }

    pub fn deficits(&mut self, doctrina: &Doctrina) -> Vec<Evento> {
        // Dar un turno al bus para resolver la avería antes de notificar otra vez.
        if std::mem::take(&mut self.revision_averia) {
            return Vec::new();
        }
        let mut salida = Vec::new();
        for id in &self.activas {
            let Some(incidente) = self.incidentes.get(id) else {
                continue;
            };
            let pedidas = doctrina.demanda_para(incidente).get(&TipoUnidad::Bomberos).copied().unwrap_or(0);
            let asignadas = self.asignadas(id).min(usize::from(u8::MAX)) as u8;
            let faltan = pedidas.saturating_sub(asignadas);
            if faltan > 0 && self.reportadas.insert(id.clone()) {
                salida.push(Evento::Deficit {
                    incidente: id.clone(),
                    tipo: TipoUnidad::Bomberos,
                    pedidas,
                    asignadas,
                    faltan,
                });
            }
        }
        salida
    }

    pub fn resumen(&self) -> EstadoFlota {
        let mut salida = EstadoFlota::default();
        for (id, unidad) in &self.unidades {
            if unidad.unidad.tipo != TipoUnidad::Bomberos {
                continue;
            }
            if !unidad.disponible {
                salida.indisponibles.push(id.clone());
            } else if let Some(i) = &unidad.incidente {
                salida.ocupadas.push((id.clone(), i.clone()));
            } else {
                salida.libres.push(id.clone());
            }
        }
        salida
    }
}
