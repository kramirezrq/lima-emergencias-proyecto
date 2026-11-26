use lima_contratos::{Agente, AgenteId, CamaId, ClinicaId, Contexto, Evento, Libres, Mensaje};

/// Hace de E9: una clínica con camas fijas; deriva a `siguiente` cuando se queda sin cupo.
pub struct ClinicaFalsa {
    id: ClinicaId,
    libres: Libres,
    siguiente: Option<ClinicaId>,
    anunciada: bool,
}

impl ClinicaFalsa {
    pub fn nueva(id: &str, libres: Libres, siguiente: Option<&str>) -> Self {
        Self { id: ClinicaId::nuevo(id), libres, siguiente: siguiente.map(ClinicaId::nuevo), anunciada: false }
    }

    fn disponibilidad(&self) -> Evento {
        Evento::CamasDisponibles { clinica: self.id.clone(), libres: self.libres }
    }
}

impl Agente for ClinicaFalsa {
    fn id(&self) -> AgenteId { AgenteId::nuevo(&format!("clinica-falsa-{}", self.id)) }

    fn escucha(&self, evento: &Evento) -> bool { matches!(evento, Evento::ReservaSolicitud { .. }) }

    fn al_tick(&mut self, _ctx: &Contexto) -> Vec<Evento> {
        if self.anunciada { return Vec::new(); }
        self.anunciada = true;
        vec![self.disponibilidad()]
    }

    fn manejar(&mut self, entrada: &Mensaje, _ctx: &Contexto) -> Vec<Evento> {
        let Evento::ReservaSolicitud { incidente, especialidad, .. } = &entrada.evento else { return Vec::new() };
        if !self.libres.tomar(*especialidad) {
            let Some(a) = self.siguiente.clone() else { return Vec::new() };
            return vec![Evento::Derivacion { de: self.id.clone(), a, motivo: format!("sin cupo {especialidad:?}") }];
        }
        let cama = CamaId::nuevo(&format!("{especialidad:?}-{}", self.libres.de(*especialidad) + 1));
        vec![Evento::CamaReservada { clinica: self.id.clone(), cama, incidente: incidente.clone() }, self.disponibilidad()]
    }
}
