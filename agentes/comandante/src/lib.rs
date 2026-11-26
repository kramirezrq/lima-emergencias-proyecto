//! E8 · Comandante (Águila). Ver docs/agentes/E8-comandante.md
//!
//! El Comandante es el supervisor humano del sistema. En esta versión:
//! - escucha los 6 eventos que pide su documento,
//! - recuerda los planes propuestos que esperan una decisión,
//! - y NO publica nada por su cuenta: con `requiere_aprobacion = true`
//!   ningún plan se aprueba sin que lo decida una persona.
use lima_contratos::{Agente, AgenteId, Contexto, Evento, Mensaje, PlanId};
use std::collections::BTreeSet;

/// Planes que E5 propuso y que todavía esperan una decisión humana.
#[derive(Default)]
pub struct Comandante {
    // BTreeSet = lista de números de plan sin repetidos y siempre ordenada.
    pendientes: BTreeSet<PlanId>,
}

impl Comandante {
    /// Ids de los planes propuestos que aún esperan decisión, de menor a mayor.
    pub fn pendientes(&self) -> Vec<PlanId> {
        self.pendientes.iter().copied().collect()
    }
}

impl Agente for Comandante {
    // Nombre con el que el simulador reconoce a este agente.
    fn id(&self) -> AgenteId {
        AgenteId::nuevo("comandante")
    }

    // El simulador pregunta: "¿te interesa este evento?". Respondemos sí (true)
    // solo para los 6 eventos de nuestro documento.
    fn escucha(&self, evento: &Evento) -> bool {
        matches!(
            evento,
            Evento::PlanPropuesto { .. }      // plan que propone E5
                | Evento::UnidadAsignada { .. }  // unidad asignada a un incidente
                | Evento::UnidadEn { .. }        // posición de una unidad
                | Evento::CalleCerrada { .. }    // calle cerrada
                | Evento::UnidadSinSenal { .. }  // unidad que dejó de responder (E10)
                | Evento::ReporteDeCampo { .. } // reporte de radio, puede ser dudoso (E10)
        )
    }

    // Se ejecuta por cada evento que escuchamos. Lo que devuelve se publica.
    fn manejar(&mut self, entrada: &Mensaje, _ctx: &Contexto) -> Vec<Evento> {
        // Si llega un plan propuesto, anotamos su número como "pendiente".
        if let Evento::PlanPropuesto { plan } = &entrada.evento {
            self.pendientes.insert(plan.plan_id);
        }
        // Lista vacía = no publicamos nada. La aprobación la decide una persona.
        Vec::new()
    }
}

#[cfg(test)]
mod pruebas {
    use super::*;

    // Convierte un texto JSON en un evento (para armar ejemplos).
    fn evento(json: &str) -> Evento {
        serde_json::from_str(json).expect("evento de ejemplo válido")
    }

    /// Un ejemplo de cada evento que el Comandante escucha (los de su documento).
    const EJEMPLOS: [&str; 6] = [
        r#"{"ev":"PlanPropuesto","plan_id":1,"asignaciones":[],"flujo":0,"demanda_total":0}"#,
        r#"{"ev":"UnidadAsignada","unidad":"U-1","incidente":"INC-1"}"#,
        r#"{"ev":"UnidadEn","unidad":"U-1","nodo":1,"restante_m":10.0}"#,
        r#"{"ev":"CalleCerrada","arista":1,"motivo":"x","emisor":"MML","latencia_s":1.0,"confiabilidad":0.9}"#,
        r#"{"ev":"UnidadSinSenal","unidad":"U-1","ultimo_nodo":1,"silencio_s":40.0}"#,
        r#"{"ev":"ReporteDeCampo","unidad":"U-1","categoria":"Averia","nodo":1,"detalle":"DUDOSO: falla el motor","confianza":0.4}"#,
    ];

    // Prueba 1: escucha los 6 eventos de su documento y no escucha otros.
    #[test]
    fn escucha_lo_que_dice_su_documento() {
        let agente = Comandante::default();
        for json in EJEMPLOS {
            assert!(agente.escucha(&evento(json)), "debe escuchar {json}");
        }
        assert!(!agente.escucha(&evento(r#"{"ev":"IncidenteReportado","id":"INC-1","tipo":"robo","nodo":1,"distrito":"Surco","gravedad":3,"nivel_emergencia":1}"#)));
    }

    // Carga el mapa y la doctrina reales para armar el contexto de las pruebas.
    fn contexto_de_prueba() -> (lima_contratos::MapaDeLima, lima_contratos::Doctrina) {
        let mapa = lima_contratos::MapaDeLima::desde_json(include_str!(
            "../../../datos/mapa_ejemplo.json"
        ))
        .expect("mapa");
        let doctrina =
            lima_contratos::Doctrina::desde_json(include_str!("../../../datos/doctrina.json"))
                .expect("doctrina");
        (mapa, doctrina)
    }

    // Prueba 2: recuerda los planes propuestos (ordenados) y no publica nada.
    #[test]
    fn recuerda_los_planes_propuestos_y_no_publica_nada_todavia() {
        let (mapa, doctrina) = contexto_de_prueba();
        let ctx = Contexto {
            ahora_s: 20.0,
            mapa: &mapa,
            doctrina: &doctrina,
        };
        let mut agente = Comandante::default();
        // Mandamos el plan 2 y luego el 1, para comprobar que quedan ordenados.
        for id in [2, 1] {
            let json = format!(
                r#"{{"ev":"PlanPropuesto","plan_id":{id},"asignaciones":[],"flujo":0,"demanda_total":0}}"#
            );
            let entrada = Mensaje {
                t: 20.0,
                origen: "despachador".into(),
                evento: evento(&json),
            };
            assert!(agente.manejar(&entrada, &ctx).is_empty());
        }
        assert_eq!(agente.pendientes(), vec![PlanId(1), PlanId(2)]);
    }

    // Prueba 3 (criterio 1): con aprobación obligatoria, ningún plan se aprueba solo.
    #[test]
    fn con_aprobacion_obligatoria_ningun_plan_se_aprueba_solo() {
        let (mapa, doctrina) = contexto_de_prueba();
        // Comprobamos que la doctrina de prueba realmente exige aprobación.
        assert!(
            doctrina.reglas.requiere_aprobacion,
            "esta prueba parte de una doctrina que exige aprobación"
        );
        let ctx = Contexto {
            ahora_s: 20.0,
            mapa: &mapa,
            doctrina: &doctrina,
        };
        let mut agente = Comandante::default();
        // Con cualquiera de los 6 eventos, el agente no debe publicar nada.
        for json in EJEMPLOS {
            let entrada = Mensaje {
                t: 20.0,
                origen: "prueba".into(),
                evento: evento(json),
            };
            let salidas = agente.manejar(&entrada, &ctx);
            assert!(
                salidas.is_empty(),
                "sin decisión humana no se publica nada, pero salió {salidas:?} con {json}"
            );
        }
    }
}
