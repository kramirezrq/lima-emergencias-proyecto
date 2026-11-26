//! Plazos de E9 en segundos de simulación (`ctx.ahora_s`), nunca con el reloj del sistema.
//! Son supuestos del equipo: la doctrina no trae nada de clínicas todavía.
use lima_contratos::Especialidad;
use serde::{Deserialize, Serialize};

/// Las tres especialidades, de la más grave a la menos grave.
pub const ESPECIALIDADES: [Especialidad; 3] = [Especialidad::Uci, Especialidad::Emerg, Especialidad::Gen];

/// UCI > EMERG > GEN. Sirve para decidir si un pedido repetido sube de nivel.
pub fn gravedad(e: Especialidad) -> u8 {
    match e {
        Especialidad::Uci => 3,
        Especialidad::Emerg => 2,
        Especialidad::Gen => 1,
    }
}

/// Nombre de la especialidad tal como aparece en el JSON.
pub fn sigla(e: Especialidad) -> &'static str {
    match e {
        Especialidad::Uci => "UCI",
        Especialidad::Emerg => "EMERG",
        Especialidad::Gen => "GEN",
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct Politica {
    /// Cuánto se guarda una cama en la clínica destino tras una derivación.
    pub retencion_s: f64,
    /// Cuánto espera una reserva confirmada a que llegue la unidad.
    pub llegada_s: f64,
    pub estancia_uci_s: f64,
    pub estancia_emerg_s: f64,
    pub estancia_gen_s: f64,
}

impl Default for Politica {
    fn default() -> Self {
        Self {
            retencion_s: 600.0,
            llegada_s: 1_800.0,
            estancia_uci_s: 7_200.0,
            estancia_emerg_s: 3_600.0,
            estancia_gen_s: 5_400.0,
        }
    }
}

impl Politica {
    /// Cuánto se queda el paciente antes del alta (en la simulación).
    pub fn estancia_s(&self, e: Especialidad) -> f64 {
        match e {
            Especialidad::Uci => self.estancia_uci_s,
            Especialidad::Emerg => self.estancia_emerg_s,
            Especialidad::Gen => self.estancia_gen_s,
        }
    }
}

#[cfg(test)]
mod pruebas {
    use super::*;

    #[test]
    fn uci_es_la_mas_grave() {
        assert!(gravedad(Especialidad::Uci) > gravedad(Especialidad::Emerg));
        assert!(gravedad(Especialidad::Emerg) > gravedad(Especialidad::Gen));
    }

    #[test]
    fn la_sigla_coincide_con_el_json() {
        for e in ESPECIALIDADES {
            let json = serde_json::to_string(&e).unwrap();
            assert_eq!(json, format!("\"{}\"", sigla(e)));
        }
    }
}
