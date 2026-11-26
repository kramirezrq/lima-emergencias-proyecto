mod comun;
use comun::*;
use lima_contratos::*;
use lima_simulador::Simulador;

#[test]
fn cuatro_pedidas_tres_ordenes_aceptadas_producen_un_solo_faltante() {
    let (mapa, doctrina) = (mapa(), doctrina());
    let mut sim = Simulador::nuevo(&mapa, &doctrina, 1.0, 90.0);
    for a in agentes(3) {
        sim.registrar(Box::new(a));
    }
    for id in 0..3 {
        sim.inyectar(orden(1.0, &format!("BOM-{id:03}"), "INC-1"));
    }
    sim.inyectar(orden(5.0, "BOM-000", "INC-1"));
    let registro = sim.ejecutar().unwrap();
    let deficits: Vec<_> = registro.iter().filter(|m| matches!(m.evento, Evento::Deficit { .. })).collect();
    assert_eq!(deficits.len(), 1);
    assert!(matches!(
        deficits[0].evento,
        Evento::Deficit { tipo: TipoUnidad::Bomberos, pedidas: 4, asignadas: 3, faltan: 1, .. }
    ));
    // No se inventan órdenes para las unidades que sólo estaban disponibles.
    assert_eq!(registro.iter().filter(|m| matches!(m.evento, Evento::UnidadAsignada { .. })).count(), 4);
}

#[test]
fn disponible_no_es_sinonimo_de_asignada() {
    let (mapa, doctrina) = (mapa(), doctrina());
    let mut miembros = agentes(3);
    let ctx = Contexto { mapa: &mapa, doctrina: &doctrina, ahora_s: 0.0 };
    enviar(&mut miembros, &orden(0.0, "BOM-000", "INC-1"), &ctx);
    let salida = tick(&mut miembros, &ctx);
    assert!(salida.iter().any(|e| matches!(e, Evento::Deficit { pedidas: 4, asignadas: 1, faltan: 3, .. })));
    assert_eq!(miembros[0].estado_flota().unwrap().libres.len(), 2);
}

#[test]
fn lote_vacio_confirmado_por_controlador_informa_falta_total() {
    let (mapa, doctrina) = (mapa(), doctrina());
    let mut miembros = agentes(0);
    miembros[0].cerrar_lote(&IncidenteId::nuevo("INC-1")).unwrap();
    let ctx = Contexto { mapa: &mapa, doctrina: &doctrina, ahora_s: 0.0 };
    assert_eq!(
        tick(&mut miembros, &ctx),
        vec![Evento::Deficit {
            incidente: IncidenteId::nuevo("INC-1"),
            tipo: TipoUnidad::Bomberos,
            pedidas: 4,
            asignadas: 0,
            faltan: 4
        }]
    );
    assert!(tick(&mut miembros, &Contexto { ahora_s: 1.0, ..ctx }).is_empty());
}

#[test]
fn fuga_y_rescate_leen_sus_demandas_de_doctrina() {
    let (mapa, doctrina) = (mapa(), doctrina());
    for tipo in [Tipo::FugaGas, Tipo::Rescate] {
        let mut incidente = incendio("INC-1", 2);
        incidente.tipo = tipo;
        let mut miembros = agente_bomberos::Bomberos::flota_disponible(unidades(1), vec![incidente]).unwrap();
        let ctx = Contexto { mapa: &mapa, doctrina: &doctrina, ahora_s: 0.0 };
        enviar(&mut miembros, &orden(0.0, "BOM-000", "INC-1"), &ctx);
        assert!(tick(&mut miembros, &ctx)
            .iter()
            .any(|e| matches!(e, Evento::Deficit { pedidas: 2, asignadas: 1, faltan: 1, .. })));
    }
}

#[test]
fn demanda_cubierta_rechaza_una_tercera_orden_y_no_emite_deficit_falso() {
    let (mapa, doctrina) = (mapa(), doctrina());
    let mut miembros = agentes(4);
    let ctx = Contexto { mapa: &mapa, doctrina: &doctrina, ahora_s: 0.0 };
    for id in 0..3 {
        enviar(&mut miembros, &orden(0.0, &format!("BOM-{id:03}"), "INC-2"), &ctx);
    }
    assert!(matches!(miembros[2].ultimo_error(), Some(agente_bomberos::ErrorBomberos::DemandaCompleta)));
    assert_eq!(miembros[0].estado_flota().unwrap().ocupadas.len(), 2);
    assert!(!tick(&mut miembros, &ctx).iter().any(|e| matches!(e, Evento::Deficit { .. })));
}
