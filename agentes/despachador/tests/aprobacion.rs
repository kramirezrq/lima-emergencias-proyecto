mod comun;
use agente_despachador::Despachador;
use comun::*;
use lima_contratos::*;

#[test]
fn sin_aprobar_no_asigna_y_aprobacion_repetida_no_duplica() {
    let m = Mundo::nuevo();
    let mut a = Despachador::nuevo(flota(TipoUnidad::Bomberos, 3)).unwrap();
    let es = enviar(&mut a, entrada(incidente("I", Tipo::Incendio)), &m);
    assert_eq!(asignadas(&es), 0);
    let p = plan(&es);
    let es = enviar(&mut a, Evento::PlanAprobado { plan_id: p.plan_id }, &m);
    assert_eq!(asignadas(&es), 2);
    assert_eq!(
        asignadas(&enviar(
            &mut a,
            Evento::PlanAprobado { plan_id: p.plan_id },
            &m
        )),
        0
    );
}
#[test]
fn candidato_sustituido_rechaza_aprobacion_vieja() {
    let m = Mundo::nuevo();
    let mut a = Despachador::nuevo(flota(TipoUnidad::Bomberos, 3)).unwrap();
    let p1 = plan(&enviar(
        &mut a,
        entrada(incidente("I1", Tipo::Incendio)),
        &m,
    ));
    let es = enviar(&mut a, entrada(incidente("I2", Tipo::Incendio)), &m);
    let p2 = plan(&es);
    assert_eq!(p2.plan_id.0, p1.plan_id.0 + 1);
    assert!(es
        .iter()
        .any(|e| matches!(e,Evento::PlanInvalidado{plan_id,..}if *plan_id==p1.plan_id)));
    assert_eq!(
        asignadas(&enviar(
            &mut a,
            Evento::PlanAprobado {
                plan_id: p1.plan_id
            },
            &m
        )),
        0
    );
    assert_eq!(
        asignadas(&enviar(
            &mut a,
            Evento::PlanAprobado {
                plan_id: p2.plan_id
            },
            &m
        )),
        3
    );
}
#[test]
fn invalidacion_libera_y_requiere_aprobacion_nueva() {
    let m = Mundo::nuevo();
    let mut a = Despachador::nuevo(flota(TipoUnidad::Bomberos, 2)).unwrap();
    let p = plan(&enviar(&mut a, entrada(incidente("I", Tipo::Incendio)), &m));
    enviar(&mut a, Evento::PlanAprobado { plan_id: p.plan_id }, &m);
    let es = enviar(
        &mut a,
        Evento::PlanInvalidado {
            plan_id: p.plan_id,
            motivo: "cambio".into(),
        },
        &m,
    );
    let nuevo = plan(&es);
    assert_eq!(asignadas(&es), 0);
    assert!(nuevo.plan_id.0 > p.plan_id.0);
    assert_eq!(
        asignadas(&enviar(
            &mut a,
            Evento::PlanAprobado {
                plan_id: nuevo.plan_id
            },
            &m
        )),
        2
    );
}
#[test]
fn reserva_y_unidades_activas_se_respetan_en_planes_sucesivos() {
    let m = Mundo::nuevo();
    let mut a = Despachador::nuevo(flota(TipoUnidad::Ambulancia, 3)).unwrap();
    let p1 = plan(&enviar(&mut a, entrada(incidente("I1", Tipo::Medico)), &m));
    let e1 = enviar(
        &mut a,
        Evento::PlanAprobado {
            plan_id: p1.plan_id,
        },
        &m,
    );
    let p2 = plan(&enviar(&mut a, entrada(incidente("I2", Tipo::Medico)), &m));
    assert_ne!(p1.asignaciones[0].unidad, p2.asignaciones[0].unidad);
    let e2 = enviar(
        &mut a,
        Evento::PlanAprobado {
            plan_id: p2.plan_id,
        },
        &m,
    );
    let p3 = plan(&enviar(&mut a, entrada(incidente("I3", Tipo::Medico)), &m));
    assert_eq!(asignadas(&e1) + asignadas(&e2), 2);
    assert_eq!(p3.flujo, 0);
}
#[test]
fn rechazo_repropone_sin_asignar_y_evento_desconocido_no_duplica() {
    let m = Mundo::nuevo();
    let mut a = Despachador::nuevo(flota(TipoUnidad::Bomberos, 2)).unwrap();
    let p = plan(&enviar(&mut a, entrada(incidente("I", Tipo::Incendio)), &m));
    let es = enviar(
        &mut a,
        Evento::PlanRechazado {
            plan_id: p.plan_id,
            motivo: "revisar".into(),
        },
        &m,
    );
    assert_eq!(plan(&es).plan_id.0, p.plan_id.0 + 1);
    assert_eq!(asignadas(&es), 0);
    assert!(enviar(
        &mut a,
        Evento::PlanInvalidado {
            plan_id: PlanId(900),
            motivo: "obsoleto".into()
        },
        &m
    )
    .is_empty());
}
#[test]
fn duplicados_de_entrada_no_generan_planes_nuevos() {
    let m = Mundo::nuevo();
    let mut a = Despachador::nuevo(flota(TipoUnidad::Bomberos, 2)).unwrap();
    let e = entrada(incidente("I", Tipo::Incendio));
    enviar(&mut a, e.clone(), &m);
    assert!(enviar(&mut a, e, &m).is_empty());
}
#[test]
fn nueva_doctrina_revalida_antes_de_aceptar_plan() {
    let mut m = Mundo::nuevo();
    let mut a = Despachador::nuevo(flota(TipoUnidad::Bomberos, 3)).unwrap();
    let p = plan(&enviar(&mut a, entrada(incidente("I", Tipo::Incendio)), &m));
    m.doctrina.reglas.max_unidades_por_incidente = 1;
    let es = enviar(&mut a, Evento::PlanAprobado { plan_id: p.plan_id }, &m);
    assert_eq!(asignadas(&es), 0);
    assert_eq!(plan(&es).flujo, 1);
}
#[test]
fn flota_invalida_falla_con_error_tipado() {
    let u = unidad("B", TipoUnidad::Bomberos);
    assert!(Despachador::nuevo(vec![u.clone(), u]).is_err());
    assert!(Despachador::nuevo(vec![unidad("", TipoUnidad::Bomberos)]).is_err());
}
