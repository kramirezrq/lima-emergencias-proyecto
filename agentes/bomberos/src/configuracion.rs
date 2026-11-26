use crate::{
    control::{ControlFlota, EstadoUnidad},
    disponibilidad, Bomberos, ErrorBomberos, EstadoFlota,
};
use lima_contratos::*;
use std::{
    collections::BTreeSet,
    sync::{Arc, Mutex},
};

impl Bomberos {
    /// Datos que ya declaran disponibilidad: no se descuenta otra vez el 30%.
    pub fn flota_disponible(
        unidades: Vec<Unidad>,
        incidentes: Vec<Incidente>,
    ) -> Result<Vec<Self>, ErrorBomberos> {
        crear(unidades, incidentes, BTreeSet::new())
    }
    /// Flota nominal: aplica una sola vez la tasa de doctrina y la semilla del escenario.
    pub fn flota_nominal(
        unidades: Vec<Unidad>,
        incidentes: Vec<Incidente>,
        doctrina: &Doctrina,
        semilla: u64,
    ) -> Result<Vec<Self>, ErrorBomberos> {
        doctrina.validar().map_err(|e| ErrorBomberos::Doctrina(e.to_string()))?;
        let fuera =
            disponibilidad::seleccionar(&unidades, doctrina.reglas.indisponibilidad_base_flota, semilla)?;
        crear(unidades, incidentes, fuera)
    }
    pub fn estado_flota(&self) -> Result<EstadoFlota, ErrorBomberos> {
        Ok(self.central()?.resumen())
    }
    /// Para un reparto confirmado sin ninguna orden, el controlador cierra el lote vacío.
    pub fn cerrar_lote(&self, incidente: &IncidenteId) -> Result<(), ErrorBomberos> {
        self.central()?.cerrar_lote(incidente)
    }
    pub fn registrar_incidente(&self, incidente: Incidente) -> Result<(), ErrorBomberos> {
        let mut control = self.central()?;
        if let Some(anterior) = control.incidentes.get(&incidente.id) {
            if anterior != &incidente {
                return Err(ErrorBomberos::Configuracion("incidente alterado".into()));
            }
            return Ok(());
        }
        control.incidentes.insert(incidente.id.clone(), incidente);
        Ok(())
    }
}

fn crear(
    unidades: Vec<Unidad>,
    incidentes: Vec<Incidente>,
    fuera: BTreeSet<UnidadId>,
) -> Result<Vec<Bomberos>, ErrorBomberos> {
    let mut control = ControlFlota::default();
    for unidad in unidades {
        let id = unidad.id.clone();
        if control.unidades.contains_key(&id) {
            return Err(ErrorBomberos::Configuracion("unidad duplicada".into()));
        }
        control
            .unidades
            .insert(id.clone(), EstadoUnidad { unidad, disponible: !fuera.contains(&id), incidente: None });
    }
    for incidente in incidentes {
        let id = incidente.id.clone();
        if control.incidentes.insert(id, incidente).is_some() {
            return Err(ErrorBomberos::Configuracion("incidente duplicado".into()));
        }
    }
    let ids: Vec<_> = control
        .unidades
        .iter()
        .filter(|(_, u)| u.unidad.tipo == TipoUnidad::Bomberos)
        .map(|(id, _)| id.clone())
        .collect();
    let compartido = Arc::new(Mutex::new(control));
    let mut miembros: Vec<_> =
        ids.into_iter().map(|id| Bomberos::miembro(compartido.clone(), Some(id))).collect();
    miembros.push(Bomberos::miembro(compartido, None));
    Ok(miembros)
}
