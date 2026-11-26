//! E7 · Consenso. Ver docs/agentes/E7-consenso.md y agentes/consenso/README.md
//!
//! Raft propio (Ongaro y Ousterhout, 2014) sobre réplicas simuladas de la central:
//! - `log`: diseño del log de eventos (Hito 1).
//! - `nodo` y `replicacion`: elección de líder, replicación y confirmación por mayoría.
//! - `red` y `cluster`: réplicas, caídas y particiones con reloj simulado y semilla.
//! - `despacho`: estado que se arma solo con entradas confirmadas; elige reemplazos.
//! - `tiempos`: cálculo del tiempo de viaje para seleccionar reemplazos.
//! - `cruce`: reglas de cruce de distrito de la doctrina.
//! - `agente`: el `Agente` que se registra en el simulador.

pub mod agente;
pub mod cluster;
pub mod cruce;
pub mod despacho;
pub mod log;
pub mod nodo;
pub mod red;
mod replicacion;
pub mod rpc;
pub mod tiempos;

pub use agente::{Consenso, FallaDeRed, FallaProgramada};
pub use cluster::{Cluster, Confirmacion, ErrorDeConsenso};
pub use log::{Comando, Entrada};
pub use nodo::{ConfigRaft, Rol};

#[cfg(test)]
mod pruebas {
    use super::*;
    use lima_contratos::{Agente, Evento};

    fn evento(json: &str) -> Evento {
        serde_json::from_str(json).expect("evento de ejemplo válido")
    }

    #[test]
    fn escucha_lo_que_dice_su_documento() {
        let agente = Consenso::default();

        for json in [
            r#"{"ev":"IncidenteReportado","id":"INC-1","tipo":"robo","nodo":1,"distrito":"Surco","gravedad":3,"nivel_emergencia":1}"#,
            r#"{"ev":"UnidadAveriada","unidad":"U-1","causa":"x"}"#,
            r#"{"ev":"PlanAprobado","plan_id":1}"#,
            r#"{"ev":"SolicitudCruce","unidad":"U-1","de":"Surco","a":"San Borja","incidente":"INC-1","urgencia":true}"#,
        ] {
            assert!(agente.escucha(&evento(json)), "debe escuchar {json}");
        }

        assert!(!agente.escucha(&evento(r#"{"ev":"LlamadaDescartada","motivo":"falsa"}"#)));
    }

    #[test]
    fn tambien_escucha_las_asignaciones_de_e5() {
        let agente = Consenso::default();

        assert!(agente.escucha(&evento(
            r#"{"ev":"UnidadAsignada","unidad":"AMB-01","incidente":"INC-1"}"#
        )));
    }

    // Los criterios de aceptación están en tests/criterios.rs
    // y los escenarios en tests/escenarios_e7.rs.
}
