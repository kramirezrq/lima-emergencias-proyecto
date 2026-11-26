use crate::{recorrido::Recorrido, Serenazgo};
use lima_contratos::{Contexto, Evento, Incidente, IncidenteId, Tipo, UnidadId};

impl Serenazgo {
    pub(crate) fn reportada(&mut self, incidente: &Incidente, ctx: &Contexto) -> Vec<Evento> {
        if self.finalizadas.contains(&incidente.id) {
            return Vec::new();
        }
        self.incidentes.insert(incidente.id.clone(), incidente.clone());
        let mut salida = Vec::new();
        if incidente.tipo != Tipo::Rina {
            return salida;
        }
        if self.notificados.insert(incidente.id.clone()) {
            let destinatario = ctx
                .doctrina
                .incidentes
                .get(&Tipo::Rina)
                .and_then(|r| r.notificar.as_deref())
                .unwrap_or("PNP");
            salida.push(Evento::NotificarPNP {
                incidente: incidente.id.clone(),
                motivo: format!("riña reportada; aviso preventivo a {destinatario}"),
            });
        }
        if self.reservas.values().any(|id| *id == incidente.id) {
            return salida;
        }
        if incidente.distrito != self.rutas.territorio().distrito() {
            if let Some(unidad) = self.elegir_cruce(incidente, ctx) {
                salida.extend(self.asignar(
                    &unidad,
                    &incidente.id,
                    !ctx.doctrina.reglas.requiere_aprobacion,
                    ctx,
                ));
            }
            return salida;
        }
        let Some(unidad) = self.elegir(incidente, ctx) else {
            return salida;
        };
        let autorizada = !ctx.doctrina.reglas.requiere_aprobacion;
        salida.extend(self.asignar(&unidad, &incidente.id, autorizada, ctx));
        salida
    }

    fn elegir(&self, incidente: &Incidente, ctx: &Contexto) -> Option<UnidadId> {
        if incidente.distrito != self.rutas.territorio().distrito() {
            return None;
        }
        self.flota
            .values()
            .filter(|u| !self.reservas.contains_key(&u.id))
            .filter_map(|u| {
                self.rutas
                    .buscar(ctx.mapa, u.nodo, incidente.nodo)
                    .ok()
                    .flatten()
                    .map(|r| (u.id.clone(), r.costo_s))
            })
            .min_by(|a, b| a.1.total_cmp(&b.1).then_with(|| a.0.cmp(&b.0)))
            .map(|(id, _)| id)
    }

    pub(crate) fn asignar(
        &mut self,
        unidad: &UnidadId,
        incidente: &IncidenteId,
        autorizada: bool,
        ctx: &Contexto,
    ) -> Vec<Evento> {
        if self.finalizadas.contains(incidente)
            || self.atendidas.contains(&(unidad.clone(), incidente.clone()))
        {
            return Vec::new();
        }
        if let Some(salida) = self.esperar_cruce(unidad, incidente, autorizada, ctx) {
            return salida;
        }
        let (origen, tramos) = match self.preparar_orden(unidad, incidente, autorizada, ctx) {
            Ok(datos) => datos,
            Err(causa) => {
                self.avisar_orden(unidad, incidente, causa, ctx.ahora_s);
                return Vec::new();
            }
        };
        if autorizada {
            self.descartar_preselecciones(unidad, incidente);
        }
        self.reservas.insert(unidad.clone(), incidente.clone());
        let mut salida = Vec::new();
        if self.avisadas.insert((unidad.clone(), incidente.clone())) {
            salida.push(Evento::PatrullaAsignada { unidad: unidad.clone(), incidente: incidente.clone() });
        }
        if autorizada && self.autorizadas.insert(unidad.clone()) {
            self.recorridos.insert(unidad.clone(), Recorrido::nuevo(origen, ctx.ahora_s, tramos));
            salida.extend(self.posiciones(ctx));
        }
        salida
    }

    pub(crate) fn reencaminar(&mut self, ctx: &Contexto) -> Vec<Evento> {
        for id in &self.autorizadas {
            let Some(incidente) = self.reservas.get(id).and_then(|i| self.incidentes.get(i)) else {
                continue;
            };
            let Some(unidad) = self.flota.get(id) else {
                continue;
            };
            if unidad.nodo == incidente.nodo {
                continue;
            }
            let ruta = self
                .rutas_del_incidente(id, &incidente.id, ctx)
                .and_then(|r| r.detallada(ctx.mapa, unidad.nodo, incidente.nodo).ok().flatten());
            match ruta {
                Some((_, tramos)) => {
                    self.recorridos.insert(id.clone(), Recorrido::nuevo(unidad.nodo, ctx.ahora_s, tramos));
                }
                _ => {
                    self.recorridos.remove(id);
                }
            }
        }
        self.posiciones(ctx)
    }
}
