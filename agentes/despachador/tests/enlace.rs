mod comun;
use agente_despachador::Despachador;
use comun::*;
use lima_contratos::*;
fn listo() -> (Mundo, Despachador, Plan) {
    let m = Mundo::nuevo();
    let mut a = Despachador::nuevo(flota(TipoUnidad::Ambulancia, 3)).unwrap();
    let p = plan(&enviar(&mut a, entrada(incidente("I", Tipo::Medico)), &m));
    enviar(&mut a, Evento::PlanAprobado { plan_id: p.plan_id }, &m);
    (m, a, p)
}
#[test]
fn sin_senal_reemplaza_y_al_volver_no_duplica_asignacion() {
    let (m, mut a, p) = listo();
    let unidad = p.asignaciones[0].unidad.clone();
    let es = enviar(
        &mut a,
        Evento::UnidadSinSenal {
            unidad: unidad.clone(),
            ultimo_nodo: NodoId(1),
            silencio_s: 40.0,
        },
        &m,
    );
    let nuevo = plan(&es);
    assert_eq!(asignadas(&es), 0);
    assert_eq!(nuevo.flujo, 1);
    assert_ne!(nuevo.asignaciones[0].unidad, unidad);
    enviar(
        &mut a,
        Evento::PlanAprobado {
            plan_id: nuevo.plan_id,
        },
        &m,
    );
    let es = enviar(
        &mut a,
        Evento::SenalRecuperada {
            unidad,
            nodo: NodoId(2),
        },
        &m,
    );
    assert_eq!(asignadas(&es), 0);
    assert!(a.plan_pendiente().is_none());
}
#[test]
fn sin_acuse_queda_bloqueada_aunque_llegue_gps() {
    let (m, mut a, p) = listo();
    let unidad = p.asignaciones[0].unidad.clone();
    let es = enviar(
        &mut a,
        Evento::OrdenSinRespuesta {
            unidad: unidad.clone(),
            incidente: IncidenteId::nuevo("I"),
            intentos: 3,
        },
        &m,
    );
    let nuevo = plan(&es);
    assert_ne!(nuevo.asignaciones[0].unidad, unidad);
    let es = enviar(
        &mut a,
        Evento::UnidadEn {
            unidad: unidad.clone(),
            nodo: NodoId(1),
            restante_m: 0.0,
        },
        &m,
    );
    assert_eq!(asignadas(&es), 0);
    assert_eq!(a.plan_pendiente().unwrap().plan_id, nuevo.plan_id);
}
#[test]
fn reporte_dudoso_o_nan_no_bloquea_y_averia_confiable_si() {
    let (m, mut a, p) = listo();
    let unidad = p.asignaciones[0].unidad.clone();
    for (detalle, confianza) in [("ruido", 0.2), ("DUDOSO: avería", 0.9), ("ruido", f32::NAN)] {
        let es = enviar(
            &mut a,
            Evento::ReporteDeCampo {
                unidad: unidad.clone(),
                categoria: CategoriaRadio::Averia,
                nodo: None,
                detalle: detalle.into(),
                confianza,
            },
            &m,
        );
        assert_eq!(asignadas(&es), 0);
        assert!(!es
            .iter()
            .any(|e| matches!(e, Evento::PlanInvalidado { .. })));
    }
    let es = enviar(
        &mut a,
        Evento::ReporteDeCampo {
            unidad: unidad.clone(),
            categoria: CategoriaRadio::Averia,
            nodo: None,
            detalle: "motor".into(),
            confianza: 0.9,
        },
        &m,
    );
    assert_ne!(plan(&es).asignaciones[0].unidad, unidad);
}
#[test]
fn nueva_senal_no_resucita_una_unidad_averiada() {
    let (m, mut a, p) = listo();
    let unidad = p.asignaciones[0].unidad.clone();
    let es = enviar(
        &mut a,
        Evento::UnidadAveriada {
            unidad: unidad.clone(),
            causa: "motor".into(),
        },
        &m,
    );
    let nuevo = plan(&es);
    enviar(
        &mut a,
        Evento::SenalRecuperada {
            unidad: unidad.clone(),
            nodo: NodoId(1),
        },
        &m,
    );
    assert_ne!(a.plan_pendiente().unwrap().asignaciones[0].unidad, unidad);
    assert_eq!(
        asignadas(&enviar(
            &mut a,
            Evento::PlanAprobado {
                plan_id: nuevo.plan_id
            },
            &m
        )),
        1
    );
}
#[test]
fn escucha_todas_las_entradas_del_documento_y_no_llamadas() {
    let a = Despachador::default();
    for texto in [
        r#"{"ev":"UnidadSinSenal","unidad":"A","ultimo_nodo":1,"silencio_s":40.0}"#,
        r#"{"ev":"OrdenSinRespuesta","unidad":"A","incidente":"I","intentos":3}"#,
        r#"{"ev":"ReporteDeCampo","unidad":"A","categoria":"Averia","detalle":"motor","confianza":0.9}"#,
        r#"{"ev":"SenalRecuperada","unidad":"A","nodo":1}"#,
        r#"{"ev":"OrdenConfirmada","unidad":"A","incidente":"I","intentos":1}"#,
    ] {
        assert!(a.escucha(&serde_json::from_str::<Evento>(texto).unwrap()));
    }
    assert!(!a.escucha(&Evento::LlamadaDescartada {
        motivo: "falsa".into()
    }));
}
