mod comun;
use agente_serenazgo::Serenazgo;
use comun::*;
use lima_contratos::*;
use lima_simulador::Simulador;

#[test]
fn rina_notifica_y_reserva_sin_mover_antes_de_la_orden() {
    let (mapa, doctrina) = (mapa(), doctrina());
    let ctx = Contexto { mapa: &mapa, doctrina: &doctrina, ahora_s: 0.0 };
    let mut agente = agente();
    let salida = agente.manejar(&reporte("INC-1", 9), &ctx);
    assert_eq!(salida.iter().filter(|e| matches!(e, Evento::NotificarPNP { .. })).count(), 1);
    assert_eq!(salida.iter().filter(|e| matches!(e, Evento::PatrullaAsignada { .. })).count(), 1);
    assert!(!salida.iter().any(|e| matches!(e, Evento::UnidadEn { .. })));
    assert!(agente.ocupada(&UnidadId::nuevo("SER-1")));
    assert!(agente.manejar(&reporte("INC-1", 9), &ctx).is_empty());
    assert!(agente.al_tick(&Contexto { ahora_s: 100.0, ..ctx }).is_empty());
}

#[test]
fn simulador_desplaza_con_reloj_virtual_y_no_por_tick_de_pared() {
    let (mapa, doctrina) = (mapa(), doctrina());
    let mut sim = Simulador::nuevo(&mapa, &doctrina, 1.0, 120.0);
    sim.registrar(Box::new(agente()));
    sim.inyectar(reporte("INC-1", 9));
    sim.inyectar(orden(5.0, "INC-1"));
    let eventos = sim.ejecutar().expect("simulación finita");
    let gps: Vec<_> = eventos.iter().filter(|m| matches!(m.evento, Evento::UnidadEn { .. })).collect();
    assert!(gps.iter().all(|m| m.t >= 5.0));
    assert!(gps
        .iter()
        .any(|m| matches!(m.evento, Evento::UnidadEn { nodo: NodoId(9), restante_m: 0.0, .. })));
    assert!(gps.iter().all(|m| matches!(m.evento, Evento::UnidadEn { nodo, .. } if nodo.0 < 10)));
    assert!(gps.len() < 100);
}

#[test]
fn una_unidad_no_se_reserva_para_dos_incidentes() {
    let (mapa, doctrina) = (mapa(), doctrina());
    let ctx = Contexto { mapa: &mapa, doctrina: &doctrina, ahora_s: 0.0 };
    let mut agente = agente();
    agente.manejar(&reporte("INC-1", 2), &ctx);
    agente.manejar(&orden(0.0, "INC-1"), &ctx); // Ocupación firme, no una sugerencia provisional.
    let salida = agente.manejar(&reporte("INC-2", 3), &ctx);
    assert_eq!(salida.len(), 1);
    assert!(matches!(&salida[0], Evento::NotificarPNP { incidente, .. } if incidente.0 == "INC-2"));
    assert!(agente.manejar(&orden(0.0, "INC-2"), &ctx).is_empty());
}

#[test]
fn no_asigna_ambulancias_ni_unidades_ajenas() {
    let (mapa, doctrina) = (mapa(), doctrina());
    let ctx = Contexto { mapa: &mapa, doctrina: &doctrina, ahora_s: 0.0 };
    let mut ambulancia = unidad("AMB-1", 0);
    ambulancia.tipo = TipoUnidad::Ambulancia;
    let mut ajena = unidad("SER-2", 0);
    ajena.distrito = "Otro distrito".into();
    let mut agente = Serenazgo::con_flota(territorio(), vec![ambulancia, ajena]);
    let salida = agente.manejar(&reporte("INC-1", 2), &ctx);
    assert!(!salida.iter().any(|e| matches!(e, Evento::PatrullaAsignada { .. })));
}

#[test]
fn cruce_aislado_no_amplia_el_territorio_de_hito_uno() {
    let (mapa, doctrina) = (mapa(), doctrina());
    let ctx = Contexto { mapa: &mapa, doctrina: &doctrina, ahora_s: 0.0 };
    let mut agente = agente();
    let cruce = mensaje(
        0.0,
        Evento::CruceAcordado {
            unidad: UnidadId::nuevo("SER-1"),
            de: "Distrito de prueba".into(),
            a: "Otro distrito".into(),
            incidente: IncidenteId::nuevo("INC-1"),
            termino: 1,
        },
    );
    assert!(agente.escucha(&cruce.evento));
    assert!(agente.manejar(&cruce, &ctx).is_empty());
    assert!(!agente
        .manejar(&reporte("INC-1", 10), &ctx)
        .iter()
        .any(|e| matches!(e, Evento::PatrullaAsignada { .. })));
}

#[test]
fn calle_sin_salida_detiene_y_reapertura_reanuda_sin_fingir_averia() {
    let (mut mapa, doctrina) = (mapa(), doctrina());
    mapa.aristas.retain(|a| a.id.0 < 9);
    let ctx = Contexto { mapa: &mapa, doctrina: &doctrina, ahora_s: 0.0 };
    let mut agente = agente();
    agente.manejar(&reporte("INC-1", 9), &ctx);
    agente.manejar(&orden(0.0, "INC-1"), &ctx);
    // La entrada JSON ejercita exactamente el contrato de la calle, sin emisor inventado.
    let cierre: Evento = serde_json::from_value(serde_json::json!({
        "ev":"CalleCerrada", "arista":0, "motivo":"prueba", "emisor":"DISTRITO",
        "latencia_s":0.0,"confiabilidad":1.0 }))
    .expect("evento del contrato");
    let salida = agente.manejar(&mensaje(0.0, cierre), &ctx);
    assert!(!salida.iter().any(|e| matches!(e, Evento::UnidadAveriada { .. })));
    assert!(agente.al_tick(&Contexto { ahora_s: 20.0, ..ctx }).is_empty());
    agente.manejar(
        &mensaje(20.0, Evento::CalleReabierta { arista: AristaId(0) }),
        &Contexto { ahora_s: 20.0, ..ctx },
    );
    assert!(agente
        .al_tick(&Contexto { ahora_s: 120.0, ..ctx })
        .iter()
        .any(|e| matches!(e, Evento::UnidadEn { nodo: NodoId(9), restante_m: 0.0, .. })));
}
