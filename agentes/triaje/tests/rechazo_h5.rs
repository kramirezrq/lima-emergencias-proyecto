mod datos_triaje;
use agente_triaje::Triaje;
use datos_triaje::{datos, reporte};
use lima_contratos::*;
fn msg(evento: Evento) -> Mensaje {
    Mensaje { t: 10.0, origen: "comandante-sintetico".into(), evento }
}
fn plan(n: u32, id: &str) -> Evento {
    Evento::PlanPropuesto {
        plan: Plan {
            plan_id: PlanId(n),
            asignaciones: vec![Asignacion {
                unidad: UnidadId::nuevo("U"),
                incidente: IncidenteId::nuevo(id),
                tipo_ambulancia: None,
            }],
            flujo: 1,
            demanda_total: 1,
            deficit: vec![],
        },
    }
}
fn rechazar(n: u32) -> Evento {
    Evento::PlanRechazado { plan_id: PlanId(n), motivo: "revisar".into() }
}
fn ids(es: Vec<Evento>) -> Vec<String> {
    es.into_iter()
        .map(|e| match e {
            Evento::PrioridadIncidente { id, .. } => id.0,
            _ => panic!("E6 sólo prioriza"),
        })
        .collect()
}
#[test]
fn un_rechazo_conocido_reprioriza_y_no_se_aplica_dos_veces() {
    let (d, m) = datos();
    let ctx = Contexto { ahora_s: 10.0, doctrina: &d, mapa: &m };
    let mut a = Triaje::default();
    a.manejar(&reporte("A", 0.0, 3), &ctx);
    a.manejar(&reporte("B", 1.0, 3), &ctx);
    a.manejar(&msg(plan(1, "A")), &ctx);
    assert_eq!(ids(a.manejar(&msg(rechazar(1)), &ctx)), vec!["B", "A"]);
    assert!(a.manejar(&msg(rechazar(1)), &ctx).is_empty());
    a.manejar(&msg(plan(2, "B")), &ctx);
    assert_eq!(ids(a.manejar(&msg(rechazar(2)), &ctx)), vec!["A", "B"]);
}
#[test]
fn planes_viejos_desconocidos_y_aprobados_no_se_rechazan() {
    let (d, m) = datos();
    let ctx = Contexto { ahora_s: 10.0, doctrina: &d, mapa: &m };
    let mut a = Triaje::default();
    a.manejar(&reporte("A", 0.0, 3), &ctx);
    a.manejar(&reporte("B", 1.0, 3), &ctx);
    assert!(a.manejar(&msg(rechazar(9)), &ctx).is_empty());
    a.manejar(&msg(plan(2, "A")), &ctx);
    a.manejar(&msg(plan(1, "B")), &ctx);
    assert!(a.manejar(&msg(rechazar(1)), &ctx).is_empty());
    a.manejar(&msg(Evento::PlanAprobado { plan_id: PlanId(2) }), &ctx);
    assert!(a.manejar(&msg(rechazar(2)), &ctx).is_empty());
    a.manejar(&msg(plan(2, "A")), &ctx);
    assert!(a.manejar(&msg(rechazar(2)), &ctx).is_empty());
}
#[test]
fn el_rechazo_no_degrada_la_prioridad_clinica() {
    let (d, m) = datos();
    let ctx = Contexto { ahora_s: 10.0, doctrina: &d, mapa: &m };
    let mut a = Triaje::default();
    a.manejar(&reporte("CRITICO", 0.0, 5), &ctx);
    a.manejar(&reporte("LEVE", 1.0, 1), &ctx);
    a.manejar(&msg(plan(1, "CRITICO")), &ctx);
    assert_eq!(ids(a.manejar(&msg(rechazar(1)), &ctx)), vec!["CRITICO", "LEVE"]);
}

#[test]
fn un_plan_invalidado_tampoco_puede_repriorizar_por_un_rechazo_atrasado() {
    let (d, m) = datos();
    let ctx = Contexto { ahora_s: 10.0, doctrina: &d, mapa: &m };
    let mut a = Triaje::default();
    a.manejar(&reporte("A", 0.0, 3), &ctx);
    a.manejar(&reporte("B", 1.0, 3), &ctx);
    a.manejar(&msg(plan(1, "A")), &ctx);
    a.manejar(&msg(Evento::PlanInvalidado { plan_id: PlanId(1), motivo: "plan ya retirado".into() }), &ctx);
    assert!(a.manejar(&msg(rechazar(1)), &ctx).is_empty());
}
