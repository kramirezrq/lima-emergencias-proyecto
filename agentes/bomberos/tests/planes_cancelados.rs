mod comun;
use agente_bomberos::ErrorBomberos;
use comun::*;
use lima_contratos::*;
fn invalida(t: f64, id: u32, origen: &str) -> Mensaje {
    Mensaje {
        t,
        origen: origen.into(),
        evento: Evento::PlanInvalidado { plan_id: PlanId(id), motivo: "cancelación de prueba".into() },
    }
}
fn asigna(t: f64, unidad: &str, incidente: &str, plan: Option<u32>) -> Mensaje {
    let mut m = orden(t, unidad, incidente);
    if let Evento::UnidadAsignada { plan_id, .. } = &mut m.evento {
        *plan_id = plan.map(PlanId);
    }
    m
}
#[test]
fn cancela_libera_no_averia_y_no_reanuda_orden_tardia_pero_si_plan_nuevo() {
    let (m, d) = (mapa(), doctrina());
    let mut a = agentes(1);
    let ctx = Contexto { mapa: &m, doctrina: &d, ahora_s: 0.0 };
    enviar(&mut a, &asigna(0.0, "BOM-000", "INC-1", Some(1)), &ctx);
    enviar(&mut a, &invalida(10.0, 1, "comandante"), &Contexto { ahora_s: 10.0, ..ctx });
    assert_eq!(a[0].estado_flota().unwrap().libres, vec![UnidadId::nuevo("BOM-000")]);
    assert!(a[0].estado_flota().unwrap().indisponibles.is_empty());
    assert!(!tick(&mut a, &Contexto { ahora_s: 20.0, ..ctx })
        .iter()
        .any(|e| matches!(e,Evento::UnidadEn{restante_m,..}if *restante_m>0.0)));
    assert!(enviar(&mut a, &asigna(20.0, "BOM-000", "INC-1", Some(1)), &Contexto { ahora_s: 20.0, ..ctx })
        .is_empty());
    assert!(matches!(a[0].ultimo_error(), Some(ErrorBomberos::PlanInvalidado(1))));
    assert!(enviar(&mut a, &asigna(21.0, "BOM-000", "INC-1", Some(2)), &Contexto { ahora_s: 21.0, ..ctx })
        .iter()
        .any(|e| matches!(e,Evento::UnidadEn{restante_m,..}if *restante_m>0.0)));
    enviar(&mut a, &invalida(22.0, 1, "comandante"), &Contexto { ahora_s: 22.0, ..ctx });
    assert_eq!(a[0].estado_flota().unwrap().ocupadas.len(), 1);
    assert!(tick(&mut a, &Contexto { ahora_s: 23.0, ..ctx })
        .iter()
        .any(|e| matches!(e,Evento::UnidadEn{restante_m,..}if *restante_m>0.0)));
}
#[test]
fn doctrina_no_permite_cancelacion_externa_pero_si_el_aviso_interno_de_e5() {
    let (m, mut d) = (mapa(), doctrina());
    d.reglas.permitir_invalidar_plan_aprobado = false;
    let mut a = agentes(1);
    let ctx = Contexto { mapa: &m, doctrina: &d, ahora_s: 0.0 };
    enviar(&mut a, &asigna(0.0, "BOM-000", "INC-1", Some(1)), &ctx);
    enviar(&mut a, &invalida(5.0, 1, "comandante"), &Contexto { ahora_s: 5.0, ..ctx });
    assert_eq!(a[0].estado_flota().unwrap().ocupadas.len(), 1);
    enviar(&mut a, &invalida(6.0, 1, "despachador"), &Contexto { ahora_s: 6.0, ..ctx });
    assert_eq!(a[0].estado_flota().unwrap().libres.len(), 1);
}
#[test]
fn cancelar_plan_ajeno_no_detiene_orden_sin_plan() {
    let (m, d) = (mapa(), doctrina());
    let mut a = agentes(1);
    let ctx = Contexto { mapa: &m, doctrina: &d, ahora_s: 0.0 };
    enviar(&mut a, &asigna(0.0, "BOM-000", "INC-1", None), &ctx);
    enviar(&mut a, &invalida(5.0, 1, "despachador"), &Contexto { ahora_s: 5.0, ..ctx });
    assert!(tick(&mut a, &Contexto { ahora_s: 10.0, ..ctx })
        .iter()
        .any(|e| matches!(e,Evento::UnidadEn{restante_m,..}if *restante_m>0.0)));
}
#[test]
fn observador_primero_y_cancelacion_repetida_no_liberan_otro_plan() {
    let (m, d) = (mapa(), doctrina());
    let mut a = agentes(2);
    let ctx = Contexto { mapa: &m, doctrina: &d, ahora_s: 0.0 };
    enviar(&mut a, &asigna(0.0, "BOM-000", "INC-1", Some(1)), &ctx);
    enviar(&mut a, &asigna(0.0, "BOM-001", "INC-2", Some(2)), &ctx);
    a.reverse();
    for _ in 0..2 {
        enviar(&mut a, &invalida(5.0, 1, "despachador"), &Contexto { ahora_s: 5.0, ..ctx });
    }
    assert_eq!(
        a[0].estado_flota().unwrap().ocupadas,
        vec![(UnidadId::nuevo("BOM-001"), IncidenteId::nuevo("INC-2"))]
    );
    let ev = tick(&mut a, &Contexto { ahora_s: 10.0, ..ctx });
    assert!(!ev
        .iter()
        .any(|e| matches!(e,Evento::UnidadEn{unidad,restante_m,..}if unidad.0=="BOM-000"&&*restante_m>0.0)));
    assert!(ev
        .iter()
        .any(|e| matches!(e,Evento::UnidadEn{unidad,restante_m,..}if unidad.0=="BOM-001"&&*restante_m>0.0)));
}
