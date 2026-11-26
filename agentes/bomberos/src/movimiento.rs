use crate::{viaje::Posicion, Bomberos, ErrorBomberos};
use lima_contratos::{Contexto, Evento};

impl Bomberos {
    pub(crate) fn tick(&mut self, ctx: &Contexto) -> Result<Vec<Evento>, ErrorBomberos> {
        self.validar_contexto(ctx)?;
        if self.unidad.is_none() {
            return Ok(self.central()?.deficits(ctx.doctrina));
        }
        self.avanzar(ctx)
    }

    pub(crate) fn avanzar(&mut self, ctx: &Contexto) -> Result<Vec<Evento>, ErrorBomberos> {
        let id = self.unidad.clone().ok_or(ErrorBomberos::SinUnidad)?;
        let (nodo, disponible) = {
            let control = self.central()?;
            let unidad =
                control.unidades.get(&id).ok_or_else(|| ErrorBomberos::UnidadDesconocida(id.0.clone()))?;
            (unidad.unidad.nodo, unidad.disponible)
        };
        if !disponible {
            return Ok(self.avisar_indisponibilidad());
        }
        if !ctx.mapa.nodos.iter().any(|n| n.id == nodo) {
            return Err(ErrorBomberos::NodoInexistente(nodo.0));
        }
        let posicion = match &self.viaje {
            Some(viaje) => viaje.posicion(ctx.ahora_s)?,
            None => Posicion { nodo, restante_m: 0.0 },
        };
        let intervalo = ctx.doctrina.enlace.silencio_max_s / 2.0;
        if self.ultima_posicion == Some(posicion) && ctx.ahora_s - self.ultima_gps_s < intervalo {
            return Ok(Vec::new());
        }
        {
            let mut control = self.central()?;
            if let Some(unidad) = control.unidades.get_mut(&id) {
                unidad.unidad.nodo = posicion.nodo;
            }
        }
        self.ultima_posicion = Some(posicion);
        self.ultima_gps_s = ctx.ahora_s;
        Ok(vec![Evento::UnidadEn { unidad: id, nodo: posicion.nodo, restante_m: posicion.restante_m }])
    }

    fn avisar_indisponibilidad(&mut self) -> Vec<Evento> {
        if self.indisponibilidad_avisada {
            return Vec::new();
        }
        let Some(unidad) = self.unidad.clone() else {
            return Vec::new();
        };
        self.indisponibilidad_avisada = true;
        vec![Evento::UnidadAveriada {
            unidad,
            causa: "indisponibilidad inicial simulada de la flota nominal".into(),
        }]
    }
}
