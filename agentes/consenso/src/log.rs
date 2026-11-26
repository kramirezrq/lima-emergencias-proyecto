//! Diseño del log de eventos (Hito 1 de E7).
//!
//! Cada réplica de la central guarda la misma lista de `Entrada`. Una entrada solo
//! cambia el estado de despacho cuando está **confirmada** (la tiene la mayoría).
//! Los índices empiezan en 1; el índice 0 significa «log vacío» y tiene término 0.
use lima_contratos::{IncidenteId, NodoId, PlanId, UnidadId};
use serde::{Deserialize, Serialize};

/// Lo que se replica. Son hechos del despacho, no mensajes de Raft.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "cmd")]
pub enum Comando {
    /// Entrada vacía que el líder agrega al ganar, para confirmar lo de términos anteriores.
    Nada,
    RegistrarIncidente {
        incidente: IncidenteId,
        nodo: NodoId,
        distrito: String,
    },
    /// E5 asignó esta unidad (aprendido de `UnidadAsignada`); E7 no lo vuelve a publicar.
    Asignar {
        incidente: IncidenteId,
        unidad: UnidadId,
    },
    AprobarPlan {
        plan_id: PlanId,
    },
    MarcarAveriada {
        unidad: UnidadId,
    },
    /// Decisión propia de E7: reemplaza la unidad averiada. Se publica como `UnidadAsignada`.
    Reasignar {
        incidente: IncidenteId,
        sale: UnidadId,
        entra: UnidadId,
    },
    /// Cruce de distrito acordado. Se publica como `CruceAcordado`.
    AcordarCruce {
        unidad: UnidadId,
        de: String,
        a: String,
        incidente: IncidenteId,
    },
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Entrada {
    pub termino: u64,
    pub comando: Comando,
}

#[derive(Debug, Clone, Default, PartialEq)]
pub struct Log {
    entradas: Vec<Entrada>,
}

impl Log {
    /// Índice de la última entrada (0 si está vacío).
    pub fn ultimo_indice(&self) -> usize {
        self.entradas.len()
    }

    pub fn ultimo_termino(&self) -> u64 {
        self.termino_en(self.ultimo_indice()).unwrap_or(0)
    }

    /// Término de la entrada `indice`; `Some(0)` para el índice 0 y `None` si no existe.
    pub fn termino_en(&self, indice: usize) -> Option<u64> {
        if indice == 0 {
            return Some(0);
        }
        self.entradas.get(indice - 1).map(|e| e.termino)
    }

    pub fn entrada(&self, indice: usize) -> Option<&Entrada> {
        if indice == 0 {
            return None;
        }
        self.entradas.get(indice - 1)
    }

    /// Copia de las entradas desde `indice` (incluido) hasta el final.
    pub fn desde(&self, indice: usize) -> Vec<Entrada> {
        self.entradas
            .iter()
            .skip(indice.saturating_sub(1))
            .cloned()
            .collect()
    }

    /// Entradas `desde..=hasta`.
    pub fn rango(&self, desde: usize, hasta: usize) -> Vec<Entrada> {
        if desde == 0 || hasta < desde {
            return Vec::new();
        }
        self.entradas
            .iter()
            .skip(desde - 1)
            .take(hasta + 1 - desde)
            .cloned()
            .collect()
    }

    pub fn agregar(&mut self, entrada: Entrada) -> usize {
        self.entradas.push(entrada);
        self.ultimo_indice()
    }

    /// Regla de Raft: si una entrada nueva choca con una existente (mismo índice, otro
    /// término), se borra esa y todas las siguientes; luego se agregan las que falten.
    pub fn fusionar(&mut self, previo: usize, nuevas: Vec<Entrada>) {
        for (k, entrada) in nuevas.into_iter().enumerate() {
            let indice = previo + 1 + k;
            match self.termino_en(indice) {
                Some(t) if t == entrada.termino => continue,
                Some(_) => self.entradas.truncate(indice - 1),
                None => {}
            }
            self.entradas.push(entrada);
        }
    }

    /// ¿El log de un candidato (`indice`, `termino`) está al menos tan al día como este?
    pub fn candidato_al_dia(&self, indice: usize, termino: u64) -> bool {
        let mio = self.ultimo_termino();
        termino > mio || (termino == mio && indice >= self.ultimo_indice())
    }
}

#[cfg(test)]
mod pruebas {
    use super::*;

    fn e(termino: u64) -> Entrada {
        Entrada {
            termino,
            comando: Comando::Nada,
        }
    }

    #[test]
    fn el_indice_cero_es_el_log_vacio() {
        let log = Log::default();
        assert_eq!(log.termino_en(0), Some(0));
        assert_eq!(log.termino_en(1), None);
        assert_eq!(log.ultimo_termino(), 0);
    }

    #[test]
    fn fusionar_borra_lo_que_choca() {
        let mut log = Log::default();
        log.fusionar(0, vec![e(1), e(1), e(2)]);
        log.fusionar(1, vec![e(3)]);
        assert_eq!(log.ultimo_indice(), 2);
        assert_eq!(log.termino_en(2), Some(3));
    }

    #[test]
    fn fusionar_repetido_no_duplica() {
        let mut log = Log::default();
        log.fusionar(0, vec![e(1), e(1)]);
        log.fusionar(0, vec![e(1), e(1)]);
        assert_eq!(log.ultimo_indice(), 2);
    }

    #[test]
    fn comando_en_json() {
        let c = Comando::Asignar {
            incidente: IncidenteId::nuevo("INC-017"),
            unidad: UnidadId::nuevo("AMB-02"),
        };
        let json = serde_json::to_string(&c).unwrap();
        assert_eq!(
            json,
            r#"{"cmd":"Asignar","incidente":"INC-017","unidad":"AMB-02"}"#
        );
    }
}
