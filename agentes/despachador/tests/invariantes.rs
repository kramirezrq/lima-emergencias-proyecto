mod comun;
use agente_despachador::{Despachador, PlanificadorDespacho};
use comun::*;
use lima_contratos::{puertos::Asignador, *};
use std::collections::BTreeSet;
#[test]
fn mil_flotas_y_demandas_respetan_maximo_por_tipo_sin_duplicados() {
    let m = Mundo::nuevo();
    let a = PlanificadorDespacho::nuevo(&m.doctrina).unwrap();
    let mut semilla = 20261122u64;
    for _ in 0..1000 {
        let mut us = vec![];
        let mut esperados = 0u32;
        let mut is = vec![];
        for n in 0..5 {
            semilla = semilla.wrapping_mul(1664525).wrapping_add(1013904223);
            is.push(incidente(
                &format!("I-{n}"),
                Tipo::TODOS[(semilla as usize) % 7],
            ));
        }
        for t in [
            TipoUnidad::Ambulancia,
            TipoUnidad::Bomberos,
            TipoUnidad::Policia,
            TipoUnidad::Serenazgo,
        ] {
            semilla = semilla.wrapping_mul(1664525).wrapping_add(1013904223);
            let n = ((semilla >> 16) % 7) as u32;
            let reserva = if t == TipoUnidad::Ambulancia { 1 } else { 0 };
            let demanda: u32 = is
                .iter()
                .map(|i| u32::from(m.doctrina.demanda_para(i).get(&t).copied().unwrap_or(0)))
                .sum();
            esperados += n.saturating_sub(reserva).min(demanda);
            us.extend((0..n).map(|j| unidad(&format!("{t:?}-{j}"), t)));
        }
        let p = a.asignar(&is, &us);
        assert_eq!(p.flujo, esperados);
        assert_eq!(
            p.asignaciones.len(),
            p.asignaciones
                .iter()
                .map(|a| &a.unidad)
                .collect::<BTreeSet<_>>()
                .len()
        );
        assert_eq!(
            p.flujo + p.deficit.iter().map(|f| u32::from(f.faltan)).sum::<u32>(),
            p.demanda_total
        );
    }
}
#[test]
fn un_incidente_corregido_invalida_antes_de_reasignar() {
    let m = Mundo::nuevo();
    let mut a = Despachador::nuevo(vec![
        unidad("B", TipoUnidad::Bomberos),
        unidad("P", TipoUnidad::Policia),
    ])
    .unwrap();
    let p = plan(&enviar(&mut a, entrada(incidente("I", Tipo::Incendio)), &m));
    enviar(&mut a, Evento::PlanAprobado { plan_id: p.plan_id }, &m);
    let es = enviar(&mut a, entrada(incidente("I", Tipo::Robo)), &m);
    let nuevo = plan(&es);
    assert!(es
        .iter()
        .any(|e| matches!(e,Evento::PlanInvalidado{plan_id,..}if *plan_id==p.plan_id)));
    assert_eq!(asignadas(&es), 0);
    assert_eq!(nuevo.asignaciones[0].unidad, UnidadId::nuevo("P"));
}
#[test]
fn invalidar_un_plan_no_libera_unidades_de_otro_plan() {
    let m = Mundo::nuevo();
    let mut a = Despachador::nuevo(flota(TipoUnidad::Bomberos, 3)).unwrap();
    let p1 = plan(&enviar(
        &mut a,
        entrada(incidente("I1", Tipo::Incendio)),
        &m,
    ));
    enviar(
        &mut a,
        Evento::PlanAprobado {
            plan_id: p1.plan_id,
        },
        &m,
    );
    let p2 = plan(&enviar(
        &mut a,
        entrada(incidente("I2", Tipo::Incendio)),
        &m,
    ));
    enviar(
        &mut a,
        Evento::PlanAprobado {
            plan_id: p2.plan_id,
        },
        &m,
    );
    let nuevo = plan(&enviar(
        &mut a,
        Evento::PlanInvalidado {
            plan_id: p2.plan_id,
            motivo: "revisar".into(),
        },
        &m,
    ));
    assert_eq!(nuevo.asignaciones.len(), 1);
    assert!(!p1
        .asignaciones
        .iter()
        .any(|a| a.unidad == nuevo.asignaciones[0].unidad));
}
#[test]
fn no_se_aprueba_un_candidato_que_incluia_una_unidad_perdida() {
    let m = Mundo::nuevo();
    let mut a = Despachador::nuevo(flota(TipoUnidad::Bomberos, 2)).unwrap();
    let p = plan(&enviar(&mut a, entrada(incidente("I", Tipo::Incendio)), &m));
    enviar(
        &mut a,
        Evento::UnidadAveriada {
            unidad: p.asignaciones[0].unidad.clone(),
            causa: "motor".into(),
        },
        &m,
    );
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
fn prioridades_de_e6_y_entradas_repetidas_tienen_orden_estable() {
    let m = Mundo::nuevo();
    let mut a = Despachador::nuevo(vec![unidad("P", TipoUnidad::Policia)]).unwrap();
    enviar(&mut a, entrada(incidente("A", Tipo::Robo)), &m);
    enviar(&mut a, entrada(incidente("Z", Tipo::Robo)), &m);
    let e = Evento::PrioridadIncidente {
        id: IncidenteId::nuevo("Z"),
        prioridad_base: 5,
        prioridad: 1.0,
        orden: 1,
    };
    let p = plan(&enviar(&mut a, e.clone(), &m));
    assert_eq!(p.asignaciones[0].incidente, IncidenteId::nuevo("Z"));
    assert!(enviar(&mut a, e, &m).is_empty());
}
