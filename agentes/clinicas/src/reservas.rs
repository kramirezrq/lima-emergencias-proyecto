//! El libro de reservas: qué paciente tiene qué cama y en qué estado, y qué clínicas visitó.
//! Ciclo de vida: Libre → Retenida (tras derivar) → Reservada → Ocupada (llegó) → Libre (alta).
//! Retenida y Reservada vuelven a Libre si vence su plazo.
use lima_contratos::{CamaId, ClinicaId, Especialidad, IncidenteId, UnidadId};
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};
use std::fmt;

/// Un paciente es incidente + unidad: dos ambulancias del mismo incidente son dos pacientes.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub struct Paciente {
    pub incidente: IncidenteId,
    pub unidad: UnidadId,
}

impl fmt::Display for Paciente {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}/{}", self.incidente, self.unidad)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub enum EstadoReserva {
    /// Guardada en la clínica destino mientras la unidad va en camino tras derivar.
    Retenida { vence_s: f64 },
    /// Confirmada; se pierde si la unidad no llega a tiempo.
    Reservada { vence_s: f64 },
    /// El paciente ya llegó; se libera con el alta.
    Ocupada { alta_s: f64 },
}

impl EstadoReserva {
    /// Instante en que la cama vuelve a quedar libre si nada cambia.
    pub fn termina_s(&self) -> f64 {
        match *self {
            Self::Retenida { vence_s } | Self::Reservada { vence_s } => vence_s,
            Self::Ocupada { alta_s } => alta_s,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Reserva {
    pub clinica: ClinicaId,
    pub cama: CamaId,
    pub especialidad: Especialidad,
    pub estado: EstadoReserva,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct LibroDeReservas {
    #[serde(with = "como_lista")]
    reservas: BTreeMap<Paciente, Reserva>,
    #[serde(with = "como_lista")]
    visitadas: BTreeMap<Paciente, BTreeSet<ClinicaId>>,
    /// A dónde se derivó a cada paciente por última vez: ahí va su próximo pedido.
    #[serde(with = "como_lista")]
    derivado_a: BTreeMap<Paciente, ClinicaId>,
}

impl LibroDeReservas {
    pub fn de(&self, p: &Paciente) -> Option<&Reserva> {
        self.reservas.get(p)
    }

    pub fn anotar(&mut self, p: Paciente, r: Reserva) {
        self.reservas.insert(p, r);
    }

    pub fn quitar(&mut self, p: &Paciente) -> Option<Reserva> {
        self.reservas.remove(p)
    }

    pub fn cambiar_estado(&mut self, p: &Paciente, estado: EstadoReserva) {
        if let Some(r) = self.reservas.get_mut(p) {
            r.estado = estado;
        }
    }

    pub fn visitar(&mut self, p: &Paciente, c: &ClinicaId) {
        self.visitadas.entry(p.clone()).or_default().insert(c.clone());
    }

    pub fn visitadas(&self, p: &Paciente) -> BTreeSet<ClinicaId> {
        self.visitadas.get(p).cloned().unwrap_or_default()
    }

    pub fn derivar(&mut self, p: &Paciente, a: &ClinicaId) {
        self.derivado_a.insert(p.clone(), a.clone());
    }

    pub fn derivado_a(&self, p: &Paciente) -> Option<&ClinicaId> {
        self.derivado_a.get(p)
    }

    /// Pacientes cuya reserva terminó (vencida o con alta) en `ahora_s`, en orden estable.
    pub fn terminadas(&self, ahora_s: f64) -> Vec<Paciente> {
        self.reservas.iter().filter(|(_, r)| r.estado.termina_s() <= ahora_s).map(|(p, _)| p.clone()).collect()
    }

    /// El paciente que lleva esa unidad y tiene cama sin ocupar todavía en esa clínica.
    pub fn en_camino(&self, unidad: &UnidadId, clinica: &ClinicaId) -> Option<Paciente> {
        self.reservas
            .iter()
            .find(|(p, r)| {
                &p.unidad == unidad && &r.clinica == clinica && !matches!(r.estado, EstadoReserva::Ocupada { .. })
            })
            .map(|(p, _)| p.clone())
    }

    pub fn iter(&self) -> impl Iterator<Item = (&Paciente, &Reserva)> {
        self.reservas.iter()
    }
}

/// JSON solo acepta texto como clave: los mapas con clave `Paciente` se guardan como lista de pares.
mod como_lista {
    use serde::{Deserialize, Deserializer, Serialize, Serializer};
    use std::collections::BTreeMap;

    pub fn serialize<S: Serializer, K: Serialize, V: Serialize>(m: &BTreeMap<K, V>, s: S) -> Result<S::Ok, S::Error> {
        s.collect_seq(m.iter())
    }

    pub fn deserialize<'de, D, K, V>(d: D) -> Result<BTreeMap<K, V>, D::Error>
    where
        D: Deserializer<'de>,
        K: Deserialize<'de> + Ord,
        V: Deserialize<'de>,
    {
        Vec::<(K, V)>::deserialize(d).map(|pares| pares.into_iter().collect())
    }
}

#[cfg(test)]
mod pruebas {
    use super::*;

    fn paciente(u: &str) -> Paciente {
        Paciente { incidente: IncidenteId::nuevo("INC-1"), unidad: UnidadId::nuevo(u) }
    }

    fn reserva(estado: EstadoReserva) -> Reserva {
        Reserva {
            clinica: ClinicaId::nuevo("CLI-1"),
            cama: CamaId::nuevo("UCI-1"),
            especialidad: Especialidad::Uci,
            estado,
        }
    }

    #[test]
    fn vencen_en_el_instante_justo() {
        let mut libro = LibroDeReservas::default();
        libro.anotar(paciente("A"), reserva(EstadoReserva::Reservada { vence_s: 100.0 }));
        libro.anotar(paciente("B"), reserva(EstadoReserva::Ocupada { alta_s: 50.0 }));
        assert_eq!(libro.terminadas(49.9), Vec::<Paciente>::new());
        assert_eq!(libro.terminadas(100.0), vec![paciente("A"), paciente("B")]);
    }

    #[test]
    fn la_unidad_en_camino_no_cuenta_si_ya_esta_ocupada() {
        let mut libro = LibroDeReservas::default();
        libro.anotar(paciente("A"), reserva(EstadoReserva::Ocupada { alta_s: 9.0 }));
        assert_eq!(libro.en_camino(&UnidadId::nuevo("A"), &ClinicaId::nuevo("CLI-1")), None);
    }

    #[test]
    fn las_visitadas_se_acumulan_por_paciente() {
        let mut libro = LibroDeReservas::default();
        libro.visitar(&paciente("A"), &ClinicaId::nuevo("CLI-1"));
        libro.visitar(&paciente("A"), &ClinicaId::nuevo("CLI-2"));
        libro.visitar(&paciente("A"), &ClinicaId::nuevo("CLI-1"));
        assert_eq!(libro.visitadas(&paciente("A")).len(), 2);
        assert!(libro.visitadas(&paciente("B")).is_empty());
    }
}
