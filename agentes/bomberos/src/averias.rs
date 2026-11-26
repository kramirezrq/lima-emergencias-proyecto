use crate::{Bomberos, ErrorBomberos};
use lima_contratos::{Evento, TipoUnidad, UnidadId};
impl Bomberos {
    /// La avería de bus y la API local cambian la misma fuente de estado.
    /// Recibir una avería no vuelve a publicarla ni elige un sustituto por fuera de E7.
    pub(crate) fn marcar_averiada(&mut self, id: &UnidadId) -> Result<bool, ErrorBomberos> {
        let nueva = {
            let mut c = self.central()?;
            let Some(u) = c.unidades.get_mut(id) else {
                return Ok(false);
            };
            if u.unidad.tipo != TipoUnidad::Bomberos {
                return Ok(false);
            }
            let nueva = u.disponible;
            u.disponible = false;
            u.incidente = None;
            c.planes.remove(id);
            if nueva {
                c.revision_averia = true;
            }
            nueva
        };
        if self.unidad.as_ref() == Some(id) {
            self.viaje = None;
            self.ultima_posicion = None;
            self.indisponibilidad_avisada = true;
        }
        Ok(nueva)
    }
    /// Si la autoridad de reasignación ya notificó el faltante, el observador no lo duplica.
    pub(crate) fn deficit_ya_notificado(&mut self, e: &Evento) -> Result<(), ErrorBomberos> {
        if let Evento::Deficit { incidente, tipo: TipoUnidad::Bomberos, pedidas, asignadas, faltan } = e {
            if *faltan > 0 && u16::from(*asignadas) + u16::from(*faltan) == u16::from(*pedidas) {
                let mut c = self.central()?;
                if c.incidentes.contains_key(incidente) {
                    c.reportadas.insert(incidente.clone());
                }
            }
        }
        Ok(())
    }
}
