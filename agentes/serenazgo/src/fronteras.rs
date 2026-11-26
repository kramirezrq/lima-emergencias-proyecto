use crate::{ErrorDeSerenazgo, RutasDelDistrito, Serenazgo, Territorio};
use lima_contratos::{Contexto, Incidente, IncidenteId, UnidadId};

/// Configuración territorial explícita del operador; no es geocodificación por etiquetas.
#[derive(Debug, Clone)]
pub struct Vecino {
    pub(crate) provincia: String,
    pub(crate) territorio: Territorio,
}
impl Vecino {
    pub fn nuevo(provincia: impl Into<String>, territorio: Territorio) -> Result<Self, ErrorDeSerenazgo> {
        let provincia = provincia.into();
        if provincia.trim().is_empty() {
            return Err(ErrorDeSerenazgo::VecinoInvalido);
        }
        Ok(Self { provincia, territorio })
    }
}
impl Serenazgo {
    pub fn con_vecinos(
        mut self,
        provincia: impl Into<String>,
        vecinos: Vec<Vecino>,
    ) -> Result<Self, ErrorDeSerenazgo> {
        let provincia = provincia.into();
        let propio = self.rutas.territorio();
        if provincia.trim().is_empty() {
            return Err(ErrorDeSerenazgo::VecinoInvalido);
        }
        for vecino in vecinos {
            let nombre = vecino.territorio.distrito().to_owned();
            if vecino.provincia != provincia
                || nombre == propio.distrito()
                || propio.superpone(&vecino.territorio)
                || self.cruces.vecinos.contains_key(&nombre)
            {
                return Err(ErrorDeSerenazgo::VecinoInvalido);
            }
            self.cruces.vecinos.insert(nombre, vecino);
        }
        self.cruces.provincia = provincia;
        Ok(self)
    }
    pub(crate) fn es_externo(&self, id: &IncidenteId) -> bool {
        self.incidentes.get(id).is_some_and(|i| i.distrito != self.rutas.territorio().distrito())
    }
    pub(crate) fn rutas_vecino(&self, i: &Incidente, ctx: &Contexto) -> Option<RutasDelDistrito> {
        let vecino = self.cruces.vecinos.get(&i.distrito)?;
        let propio = self.rutas.territorio();
        if vecino.provincia != self.cruces.provincia || !vecino.territorio.contiene(i.nodo) {
            return None;
        }
        let frontera = ctx.mapa.aristas.iter().any(|a| {
            (propio.contiene(a.u) && vecino.territorio.contiene(a.v))
                || (propio.contiene(a.v) && vecino.territorio.contiene(a.u))
        });
        if !frontera {
            return None;
        }
        Some(self.rutas.en_territorio(propio.ampliado(&vecino.territorio)))
    }
    pub(crate) fn rutas_del_incidente(
        &self,
        u: &UnidadId,
        id: &IncidenteId,
        ctx: &Contexto,
    ) -> Option<RutasDelDistrito> {
        let i = self.incidentes.get(id)?;
        if i.distrito == self.rutas.territorio().distrito() {
            return Some(self.rutas.clone());
        }
        self.cruces.acuerdos.get(&(u.clone(), id.clone()))?;
        self.rutas_vecino(i, ctx)
    }
}
