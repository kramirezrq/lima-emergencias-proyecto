use agente_despachador::Despachador;
use lima_contratos::{Agente, Evento};
#[test]
fn conserva_todas_las_suscripciones_originales_y_las_de_e10() {
    let a = Despachador::default();
    for texto in [
        r#"{"ev":"IncidenteReportado","id":"I","tipo":"robo","nodo":1,"distrito":"Surco","gravedad":3,"nivel_emergencia":1}"#,
        r#"{"ev":"UnidadEn","unidad":"A","nodo":1,"restante_m":0}"#,
        r#"{"ev":"UnidadAveriada","unidad":"A","causa":"motor"}"#,
        r#"{"ev":"CalleCerrada","arista":1,"motivo":"obra","emisor":"MML","latencia_s":1,"confiabilidad":0.9}"#,
        r#"{"ev":"CamasDisponibles","clinica":"C","libres":{"UCI":1,"EMERG":1,"GEN":1}}"#,
        r#"{"ev":"PrioridadIncidente","id":"I","prioridad_base":3,"prioridad":0.6,"orden":1}"#,
        r#"{"ev":"PlanAprobado","plan_id":1}"#,
        r#"{"ev":"PlanRechazado","plan_id":1,"motivo":"revisar"}"#,
        r#"{"ev":"PlanInvalidado","plan_id":1,"motivo":"cambio"}"#,
        r#"{"ev":"UnidadSinSenal","unidad":"A","ultimo_nodo":1,"silencio_s":40}"#,
        r#"{"ev":"OrdenSinRespuesta","unidad":"A","incidente":"I","intentos":3}"#,
        r#"{"ev":"ReporteDeCampo","unidad":"A","categoria":"Averia","detalle":"motor","confianza":0.9}"#,
    ] {
        assert!(
            a.escucha(&serde_json::from_str::<Evento>(texto).unwrap()),
            "{texto}"
        );
    }
}
