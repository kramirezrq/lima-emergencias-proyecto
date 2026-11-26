mod comun;
use agente_bomberos::{Bomberos, ErrorBomberos, PlanificadorBomberos};
use comun::*;
use lima_contratos::*;

#[test]
fn gps_estacionario_mantiene_latido_sin_inundar_el_registro() {
    let (mapa, doctrina) = (mapa(), doctrina());
    let mut sim = lima_simulador::Simulador::nuevo(&mapa, &doctrina, 1.0, 90.0);
    for a in agentes(1) {
        sim.registrar(Box::new(a));
    }
    let registro = sim.ejecutar().unwrap();
    let tiempos: Vec<_> =
        registro.iter().filter(|m| matches!(m.evento, Evento::UnidadEn { .. })).map(|m| m.t).collect();
    assert_eq!(tiempos, vec![0.0, 15.0, 30.0, 45.0, 60.0, 75.0, 90.0]);
}

#[test]
fn costo_invalido_y_tiempo_hacia_atras_no_publican_movimiento() {
    let (mut mapa, doctrina) = (mapa(), doctrina());
    let mut miembros = agentes(1);
    mapa.aristas[0].vel_kmh = 0.0;
    let ctx = Contexto { mapa: &mapa, doctrina: &doctrina, ahora_s: 10.0 };
    assert!(enviar(&mut miembros, &orden(10.0, "BOM-000", "INC-1"), &ctx).is_empty());
    assert!(matches!(miembros[0].ultimo_error(), Some(ErrorBomberos::CostoInvalido(_))));
    assert!(
        enviar(&mut miembros, &orden(9.0, "BOM-000", "INC-1"), &Contexto { ahora_s: 9.0, ..ctx }).is_empty()
    );
    assert!(matches!(miembros[0].ultimo_error(), Some(ErrorBomberos::RutaInvalida)));
}

#[test]
fn extremos_ajenos_y_aristas_invalidas_tienen_error_tipado() {
    let mut mapa = mapa();
    assert!(matches!(
        PlanificadorBomberos.intentar_ruta(&mapa, NodoId(999), NodoId(2)),
        Err(ErrorBomberos::NodoInexistente(999))
    ));
    mapa.aristas[0].largo_m = f64::NAN;
    assert!(matches!(
        PlanificadorBomberos.intentar_ruta(&mapa, NodoId(0), NodoId(2)),
        Err(ErrorBomberos::CostoInvalido(_))
    ));
}

#[test]
fn registro_a_demanda_no_cambia_suscripciones_ni_acepta_mismo_id_con_datos_distintos() {
    let mut agente = Bomberos::default();
    let incidente = incendio("INC-1", 2);
    agente.registrar_incidente(incidente.clone()).unwrap();
    agente.registrar_incidente(incidente.clone()).unwrap();
    let mut otro = incidente;
    otro.nodo = NodoId(3);
    assert!(agente.registrar_incidente(otro).is_err());
    agente.cerrar_lote(&IncidenteId::nuevo("INC-1")).unwrap();
    let (mapa, doctrina) = (mapa(), doctrina());
    assert!(matches!(
        agente.al_tick(&Contexto { mapa: &mapa, doctrina: &doctrina, ahora_s: 0.0 })[0],
        Evento::Deficit { pedidas: 4, asignadas: 0, faltan: 4, .. }
    ));
}
