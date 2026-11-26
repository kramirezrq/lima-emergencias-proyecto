mod comun;
use agente_cobertura::Cobertura;
use comun::*;
use lima_contratos::{puertos::CoberturaPreventiva, *};

#[test]
fn reserva_deja_hueco_y_llegar_no_libera_sin_confirmacion() {
    let (mapa, doctrina) = (mapa(3), doctrina());
    let ctx = Contexto { mapa: &mapa, doctrina: &doctrina, ahora_s: 0.0 };
    let mut agente = Cobertura::configurada(mapa.clone(), flota(1), vec![sector(3)]).unwrap();
    assert!(matches!(agente.al_tick(&ctx)[0], Evento::Cobertura { zonas_cubiertas: 3, .. }));
    let (unidad, incidente) = (UnidadId::nuevo("SER-00"), IncidenteId::nuevo("INC-1"));
    let reserva = mensaje(Evento::PatrullaAsignada { unidad: unidad.clone(), incidente: incidente.clone() });
    assert!(matches!(agente.manejar(&reserva, &ctx)[0], Evento::Cobertura { zonas_cubiertas: 0, .. }));
    assert!(agente.cubrir(&mapa.zonas, &flota(1), 600.0).is_empty());
    agente.manejar(&gps(0, 20.0), &ctx);
    assert!(!agente.liberar(&unidad, &incidente));
    agente.manejar(&gps(2, 0.0), &ctx);
    assert_eq!(agente.ultimo_plan().unwrap().sin_cubrir.len(), 3);
    assert!(!agente.liberar(&unidad, &IncidenteId::nuevo("OTRO")));
    assert!(agente.liberar(&unidad, &incidente));
    assert!(matches!(agente.al_tick(&ctx)[0], Evento::Cobertura { zonas_cubiertas: 3, .. }));
    assert!(agente.manejar(&reserva, &ctx).is_empty());
}

#[test]
fn el_agente_observa_cierres_y_no_publica_la_ultima_cobertura_si_falla_un_costo() {
    let (mut mapa, doctrina) = (mapa(3), doctrina());
    let mut agente = Cobertura::configurada(mapa.clone(), flota(1), vec![sector(3)]).unwrap();
    let ctx = Contexto { mapa: &mapa, doctrina: &doctrina, ahora_s: 0.0 };
    agente.al_tick(&ctx);
    let cierre = mensaje(Evento::CalleCerrada {
        arista: AristaId(1),
        motivo: "prueba".into(),
        emisor: Emisor::Mml,
        latencia_s: 0.0,
        confiabilidad: 1.0,
    });
    assert!(agente.escucha(&cierre.evento));
    agente.manejar(&cierre, &ctx);
    assert_eq!(agente.ultimo_plan().unwrap().sin_cubrir, vec![ZonaId(1), ZonaId(2)]);
    let reabrir = mensaje(Evento::CalleReabierta { arista: AristaId(1) });
    agente.manejar(&reabrir, &ctx);
    assert!(agente.ultimo_plan().unwrap().sin_cubrir.is_empty());
    mapa.aristas[0].vel_kmh = f64::NAN;
    let rota = Contexto { mapa: &mapa, doctrina: &doctrina, ahora_s: 1.0 };
    let salida = agente.manejar(&gps(0, 0.0), &rota);
    assert!(matches!(salida[0], Evento::Cobertura { zonas_cubiertas: 0, .. }));
    assert!(agente.ultimo_error().is_some());
    assert!(agente.ultimo_plan().is_none());
}

#[test]
fn simulador_produce_el_hueco_de_una_reserva_sin_bucles() {
    let (mapa, doctrina) = (mapa(3), doctrina());
    let agente = Cobertura::configurada(mapa.clone(), flota(1), vec![sector(3)]).unwrap();
    let mut sim = lima_simulador::Simulador::nuevo(&mapa, &doctrina, 1.0, 10.0);
    sim.registrar(Box::new(agente));
    sim.inyectar(Mensaje {
        t: 2.0,
        origen: "despacho".into(),
        evento: Evento::UnidadAsignada {
            unidad: UnidadId::nuevo("SER-00"),
            incidente: IncidenteId::nuevo("INC-1"),
            plan_id: None,
            destino: None,
            tipo_ambulancia: None,
        },
    });
    let registro = sim.ejecutar().unwrap();
    let cobertura: Vec<_> = registro
        .iter()
        .filter_map(|m| match m.evento {
            Evento::Cobertura { zonas_cubiertas, .. } => Some((m.t, zonas_cubiertas)),
            _ => None,
        })
        .collect();
    assert_eq!(cobertura, vec![(0.0, 3), (2.0, 0)]);
}

#[test]
fn cambio_de_doctrina_o_mapa_se_refleja_sin_necesitar_un_gps_nuevo() {
    let (mut mapa, mut doctrina) = (mapa(3), doctrina());
    doctrina.tiempo_max_respuesta_s.insert(Tipo::Rina, 0);
    let mut agente = Cobertura::configurada(mapa.clone(), flota(1), vec![sector(3)]).unwrap();
    let inicial = agente.al_tick(&Contexto { mapa: &mapa, doctrina: &doctrina, ahora_s: 0.0 });
    assert!(matches!(inicial[0], Evento::Cobertura { zonas_cubiertas: 1, .. }));
    doctrina.tiempo_max_respuesta_s.insert(Tipo::Rina, 20);
    let ampliada = agente.al_tick(&Contexto { mapa: &mapa, doctrina: &doctrina, ahora_s: 1.0 });
    assert!(matches!(ampliada[0], Evento::Cobertura { zonas_cubiertas: 3, .. }));
    mapa.aristas[0].abierta = false;
    let parcial = agente.al_tick(&Contexto { mapa: &mapa, doctrina: &doctrina, ahora_s: 2.0 });
    assert!(matches!(parcial[0], Evento::Cobertura { zonas_cubiertas: 1, .. }));
    doctrina.tiempo_max_respuesta_s.remove(&Tipo::Rina);
    assert!(agente.al_tick(&Contexto { mapa: &mapa, doctrina: &doctrina, ahora_s: 3.0 }).is_empty());
    assert!(matches!(agente.ultimo_error(), Some(agente_cobertura::ErrorDeCobertura::SinUmbral(Tipo::Rina))));
}
