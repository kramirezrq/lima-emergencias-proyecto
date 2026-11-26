use crate::Serenazgo;
use lima_contratos::{Contexto, Evento, IncidenteId, UnidadId};
impl Serenazgo {
    #[allow(clippy::too_many_arguments)]
    pub(crate) fn acordar_cruce(
        &mut self,
        origen: &str,
        u: &UnidadId,
        de: &str,
        a: &str,
        id: &IncidenteId,
        termino: u64,
        ctx: &Contexto,
    ) -> Vec<Evento> {
        let clave = (u.clone(), id.clone());
        if origen != "consenso"
            || termino == 0
            || de != self.rutas.territorio().distrito()
            || !self.cruces.solicitudes.contains(&clave)
            || self.finalizadas.contains(id)
            || self.cruces.acuerdos.contains_key(&clave)
        {
            return vec![];
        }
        let Some(i) = self.incidentes.get(id) else {
            return vec![];
        };
        if a != i.distrito || !self.puede_pedir_cruce(i, ctx) {
            return vec![];
        }
        self.cruces.acuerdos.insert(clave.clone(), termino);
        let firme = !ctx.doctrina.reglas.requiere_aprobacion || self.cruces.ordenes.contains(&clave);
        self.asignar(u, id, firme, ctx)
    }
}
