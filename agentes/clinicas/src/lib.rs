//! E9 · Clínicas. Ver docs/agentes/E9-clinicas.md
//!
//! Capas (de arriba hacia abajo, nunca al revés):
//! - adaptador al sistema: `agente`, `salida`
//! - reglas: `atencion`, `reservas`, `derivacion`, `espera`, `unidades`, `recuperacion`
//! - base: `pabellon`, `camas`, `red`, `tiempos`, `politica`, `error`
mod agente;
mod atencion;
mod camas;
mod derivacion;
mod error;
mod espera;
mod pabellon;
mod politica;
mod recuperacion;
mod red;
mod reservas;
mod salida;
mod tiempos;
mod unidades;

pub use agente::Clinicas;
pub use atencion::{Decision, Estado};
pub use camas::{leer_cama, nombre_de_cama, CamasDeClinica, ManijaDeCamas};
pub use derivacion::elegir_destino;
pub use error::ErrorDeClinicas;
pub use espera::{EnEspera, ListaDeEspera};
pub use pabellon::Pabellon;
pub use politica::{gravedad, sigla, Politica, ESPECIALIDADES};
pub use recuperacion::Instantanea;
pub use red::{ClinicaDeLaRed, RedDeClinicas};
pub use reservas::{EstadoReserva, LibroDeReservas, Paciente, Reserva};
pub use salida::Salida;
pub use tiempos::MatrizDeTiempos;
pub use unidades::SeguimientoDeUnidades;

#[cfg(test)]
mod pruebas {
    use super::*;
    use lima_contratos::{Agente, Contexto, Doctrina, Evento, MapaDeLima, Mensaje};

    fn evento(json: &str) -> Evento {
        serde_json::from_str(json).expect("evento de ejemplo válido")
    }

    #[test]
    fn escucha_lo_que_dice_su_documento() {
        let agente = Clinicas::default();
        for json in [
            r#"{"ev":"UnidadAsignada","unidad":"U-1","incidente":"INC-1"}"#,
            r#"{"ev":"UnidadEn","unidad":"U-1","nodo":1,"restante_m":10.0}"#,
            r#"{"ev":"ReservaSolicitud","unidad":"U-1","incidente":"INC-1","especialidad":"UCI","riesgo_vital":true}"#,
        ] {
            assert!(agente.escucha(&evento(json)), "debe escuchar {json}");
        }
        assert!(!agente.escucha(&evento(
            r#"{"ev":"IncidenteReportado","id":"INC-1","tipo":"robo","nodo":1,"distrito":"Surco","gravedad":3,"nivel_emergencia":1}"#
        )));
    }

    /// Los criterios completos están en `tests/criterios.rs`; aquí, el ejemplo del documento.
    #[test]
    fn criterios_de_aceptacion() {
        let mapa = MapaDeLima::desde_json(include_str!("../../../datos/mapa_ejemplo.json")).unwrap();
        let doctrina = Doctrina::desde_json(include_str!("../../../datos/doctrina.json")).unwrap();
        let ctx = Contexto { ahora_s: 40.0, mapa: &mapa, doctrina: &doctrina };
        let mut agente = Clinicas::default();
        let json = r#"{"ev":"ReservaSolicitud","t":40.0,"unidad":"AMB-02","incidente":"INC-017","especialidad":"UCI","riesgo_vital":true}"#;
        let salida = agente.manejar(&serde_json::from_str::<Mensaje>(json).unwrap(), &ctx);
        assert!(salida
            .contains(&evento(r#"{"ev":"CamaReservada","clinica":"CLI-03","cama":"UCI-1","incidente":"INC-017"}"#)));
        assert!(salida.contains(&evento(
            r#"{"ev":"CamasDisponibles","clinica":"CLI-03","libres":{"UCI":0,"EMERG":4,"GEN":10}}"#
        )));
    }

    #[test]
    fn el_agente_es_send_para_el_ejecutor_tokio() {
        fn es_send<T: Send + 'static>() {}
        es_send::<Clinicas>();
    }
}
