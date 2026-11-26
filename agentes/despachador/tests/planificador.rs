mod comun;
use agente_despachador::PlanificadorDespacho;
use comun::*;
use lima_contratos::{puertos::Asignador, *};
use std::collections::BTreeSet;

#[test]
fn cuatro_ambulancias_y_cuatro_casos_dejan_una_reserva_y_deficit() {
    let m = Mundo::nuevo();
    let a = PlanificadorDespacho::nuevo(&m.doctrina).unwrap();
    let incidentes: Vec<_> = (0..4)
        .map(|i| incidente(&format!("I-{i}"), Tipo::Medico))
        .collect();
    let p = a.asignar(&incidentes, &flota(TipoUnidad::Ambulancia, 4));
    assert_eq!((p.flujo, p.demanda_total, p.deficit.len()), (3, 4, 1));
    assert_eq!(
        p.asignaciones
            .iter()
            .map(|a| &a.unidad)
            .collect::<BTreeSet<_>>()
            .len(),
        3
    );
}
#[test]
fn tipos_y_capacidad_por_incidente_respetan_doctrina() {
    let mut m = Mundo::nuevo();
    m.doctrina
        .codigos_incendio
        .insert(1, Demanda::from([(TipoUnidad::Bomberos, 30)]));
    let a = PlanificadorDespacho::nuevo(&m.doctrina).unwrap();
    let p = a.asignar(
        &[incidente("I", Tipo::Incendio)],
        &flota(TipoUnidad::Bomberos, 30),
    );
    assert_eq!(p.flujo, 12);
    assert_eq!(p.deficit[0].faltan, 18);
}
#[test]
fn triaje_i_no_recibe_ambulancia_i_y_conserva_tipo_real() {
    let m = Mundo::nuevo();
    let a = PlanificadorDespacho::nuevo(&m.doctrina).unwrap();
    let mut i = incidente("I", Tipo::Medico);
    i.triaje = Some(Triaje::I);
    let mut us = flota(TipoUnidad::Ambulancia, 2);
    us[0].tipo_ambulancia = Some(TipoAmbulancia::I);
    let p = a.asignar(&[i], &us);
    assert_eq!(p.flujo, 1);
    assert_eq!(p.asignaciones[0].unidad, us[1].id);
    assert_eq!(p.asignaciones[0].tipo_ambulancia, Some(TipoAmbulancia::III));
}
#[test]
fn calles_y_rutas_no_se_inventan_y_serenazgo_respeta_su_distrito() {
    let m = Mundo::nuevo();
    let a = PlanificadorDespacho::nuevo(&m.doctrina).unwrap();
    let mut u = unidad("S", TipoUnidad::Serenazgo);
    u.distrito = "San Borja".into();
    let mut i = incidente("I", Tipo::Rina);
    assert_eq!(a.asignar(&[i.clone()], &[u.clone()]).flujo, 0);
    i.gravedad = 5;
    assert_eq!(a.asignar(&[i], &[u]).flujo, 1);
}
#[test]
fn reserva_no_desaparece_aunque_configuren_cero() {
    let mut m = Mundo::nuevo();
    m.doctrina.reglas.reserva_minima.clear();
    let a = PlanificadorDespacho::nuevo(&m.doctrina).unwrap();
    assert_eq!(
        a.asignar(
            &[incidente("I", Tipo::Medico)],
            &flota(TipoUnidad::Ambulancia, 1)
        )
        .flujo,
        0
    );
}
#[test]
fn datos_duplicados_no_duplican_capacidad() {
    let m = Mundo::nuevo();
    let a = PlanificadorDespacho::nuevo(&m.doctrina).unwrap();
    let u = unidad("B", TipoUnidad::Bomberos);
    let i = incidente("I", Tipo::Incendio);
    let p = a.asignar(&[i.clone(), i], &[u.clone(), u]);
    assert_eq!((p.flujo, p.demanda_total), (1, 2));
}
#[test]
fn ids_positivos_consecutivos_y_doctrina_invalida_rechazada() {
    let mut m = Mundo::nuevo();
    let a = PlanificadorDespacho::nuevo(&m.doctrina).unwrap();
    for id in 1..=3 {
        assert_eq!(a.asignar(&[], &[]).plan_id, PlanId(id));
    }
    m.doctrina.incidentes.clear();
    assert!(PlanificadorDespacho::nuevo(&m.doctrina).is_err());
}
#[test]
fn mayor_prioridad_se_atendio_primero_con_la_misma_semilla() {
    let m = Mundo::nuevo();
    let a = PlanificadorDespacho::nuevo(&m.doctrina).unwrap();
    let baja = incidente("A", Tipo::Robo);
    let alta = incidente("Z", Tipo::Accidente);
    let p = a.asignar(&[baja, alta], &[unidad("P", TipoUnidad::Policia)]);
    assert_eq!(p.asignaciones[0].incidente, IncidenteId::nuevo("Z"));
}
