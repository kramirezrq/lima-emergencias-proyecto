use crate::{AveriaReplicada, ErrorReplicaPolicial, PosicionReplicada, ReplicaPolicial};
use lima_contratos::{Evento, MapaDeLima, Mensaje, NodoId, UnidadId};

impl ReplicaPolicial {
    /// Replay de mensajes reales; validación antes de mutar, duplicados/atrasados no-op.
    pub fn aplicar(&mut self, m: &Mensaje, mapa: &MapaDeLima) -> Result<bool, ErrorReplicaPolicial> {
        if m.origen != "policia" {
            return Err(ErrorReplicaPolicial::Origen);
        }
        if !m.t.is_finite() || m.t < 0.0 {
            return Err(ErrorReplicaPolicial::Datos);
        }
        match &m.evento {
            Evento::UnidadEn { unidad, nodo, restante_m } => {
                self.posicion(m.t, unidad, *nodo, *restante_m, mapa)
            }
            Evento::UnidadAveriada { unidad, causa } => self.averia(m.t, unidad, causa),
            _ => Ok(false),
        }
    }
    fn posicion(
        &mut self,
        t: f64,
        unidad: &UnidadId,
        nodo: NodoId,
        restante_m: f64,
        mapa: &MapaDeLima,
    ) -> Result<bool, ErrorReplicaPolicial> {
        if unidad.0.trim().is_empty()
            || !restante_m.is_finite()
            || restante_m < 0.0
            || !mapa.nodos.iter().any(|n| n.id == nodo)
        {
            return Err(ErrorReplicaPolicial::Datos);
        }
        let nueva = PosicionReplicada { t, nodo, restante_m };
        if let Some(vieja) = self.estado.get(unidad).and_then(|e| e.posicion.as_ref()) {
            if t < vieja.t || nueva == *vieja {
                return Ok(false);
            }
            if t == vieja.t {
                return Err(ErrorReplicaPolicial::Conflicto);
            }
        }
        self.estado.entry(unidad.clone()).or_default().posicion = Some(nueva);
        self.aplicadas += 1;
        Ok(true)
    }
    fn averia(&mut self, t: f64, unidad: &UnidadId, causa: &str) -> Result<bool, ErrorReplicaPolicial> {
        if unidad.0.trim().is_empty() || causa.trim().is_empty() {
            return Err(ErrorReplicaPolicial::Datos);
        }
        let nueva = AveriaReplicada { t, causa: causa.into() };
        if let Some(vieja) = self.estado.get(unidad).and_then(|e| e.averia.as_ref()) {
            if t < vieja.t || nueva == *vieja {
                return Ok(false);
            }
            if t == vieja.t {
                return Err(ErrorReplicaPolicial::Conflicto);
            }
        }
        self.estado.entry(unidad.clone()).or_default().averia = Some(nueva);
        self.aplicadas += 1;
        Ok(true)
    }
}
