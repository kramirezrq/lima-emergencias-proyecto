//! Lista de espera para cuando TODA la red está llena. Riesgo vital primero (Ley 27604),
//! después por orden de llegada. No existe el «rechazo»: el paciente espera la primera cama.
use crate::reservas::Paciente;
use lima_contratos::Especialidad;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct EnEspera {
    pub paciente: Paciente,
    pub especialidad: Especialidad,
    pub riesgo_vital: bool,
    pub desde_s: f64,
    turno: u64,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct ListaDeEspera {
    cola: Vec<EnEspera>,
    siguiente_turno: u64,
}

impl ListaDeEspera {
    /// Agrega al paciente; si ya estaba, solo actualiza lo que pide (y sube a riesgo vital si toca).
    pub fn agregar(&mut self, paciente: Paciente, especialidad: Especialidad, riesgo_vital: bool, ahora_s: f64) {
        if let Some(e) = self.cola.iter_mut().find(|e| e.paciente == paciente) {
            e.especialidad = especialidad;
            e.riesgo_vital |= riesgo_vital;
            return;
        }
        self.siguiente_turno += 1;
        let turno = self.siguiente_turno;
        self.cola.push(EnEspera { paciente, especialidad, riesgo_vital, desde_s: ahora_s, turno });
    }

    pub fn contiene(&self, p: &Paciente) -> bool {
        self.cola.iter().any(|e| &e.paciente == p)
    }

    pub fn quitar(&mut self, p: &Paciente) {
        self.cola.retain(|e| &e.paciente != p);
    }

    /// Saca al primero que necesita esa especialidad: riesgo vital antes, luego el más antiguo.
    pub fn siguiente_para(&mut self, e: Especialidad) -> Option<EnEspera> {
        let pos = self
            .cola
            .iter()
            .enumerate()
            .filter(|(_, x)| x.especialidad == e)
            .min_by_key(|(_, x)| (!x.riesgo_vital, x.turno))
            .map(|(i, _)| i)?;
        Some(self.cola.remove(pos))
    }

    pub fn len(&self) -> usize {
        self.cola.len()
    }

    pub fn is_empty(&self) -> bool {
        self.cola.is_empty()
    }

    /// Mayor tiempo que alguien lleva esperando (para las métricas).
    pub fn espera_maxima_s(&self, ahora_s: f64) -> f64 {
        self.cola.iter().map(|e| ahora_s - e.desde_s).fold(0.0, f64::max)
    }
}

#[cfg(test)]
mod pruebas {
    use super::*;
    use lima_contratos::{IncidenteId, UnidadId};

    fn p(n: &str) -> Paciente {
        Paciente { incidente: IncidenteId::nuevo(n), unidad: UnidadId::nuevo("AMB") }
    }

    #[test]
    fn riesgo_vital_pasa_adelante() {
        let mut l = ListaDeEspera::default();
        l.agregar(p("A"), Especialidad::Uci, false, 0.0);
        l.agregar(p("B"), Especialidad::Uci, true, 5.0);
        l.agregar(p("C"), Especialidad::Gen, true, 1.0);
        assert_eq!(l.siguiente_para(Especialidad::Uci).unwrap().paciente, p("B"));
        assert_eq!(l.siguiente_para(Especialidad::Uci).unwrap().paciente, p("A"));
        assert_eq!(l.siguiente_para(Especialidad::Uci), None);
        assert_eq!(l.len(), 1);
    }

    #[test]
    fn repetir_no_duplica_ni_pierde_el_turno() {
        let mut l = ListaDeEspera::default();
        l.agregar(p("A"), Especialidad::Uci, false, 0.0);
        l.agregar(p("B"), Especialidad::Uci, false, 1.0);
        l.agregar(p("A"), Especialidad::Uci, false, 9.0);
        assert_eq!(l.len(), 2);
        assert_eq!(l.siguiente_para(Especialidad::Uci).unwrap().paciente, p("A"));
        assert_eq!(l.espera_maxima_s(10.0), 9.0);
    }
}
