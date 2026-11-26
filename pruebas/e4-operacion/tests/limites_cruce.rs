mod comun;
use agente_consenso::Consenso;
use agente_serenazgo::{Serenazgo, Territorio, Vecino};
use comun::*;
use lima_contratos::{puertos::PlanificadorDeRuta, *};
fn patrulla() -> Serenazgo {
    Serenazgo::con_flota(
        Territorio::nuevo("Surco", [NodoId(0), NodoId(1)]).unwrap(),
        vec![unidad("SER-A", 0)],
    )
    .con_vecinos(
        "Lima",
        vec![Vecino::nuevo(
            "Lima",
            Territorio::nuevo("San Borja", [NodoId(2), NodoId(3), NodoId(4)]).unwrap(),
        )
        .unwrap()],
    )
    .unwrap()
}
fn acuerdo(origen: &str, termino: u64, inc: &str) -> Mensaje {
    Mensaje {
        t: 1.0,
        origen: origen.into(),
        evento: Evento::CruceAcordado {
            unidad: UnidadId::nuevo("SER-A"),
            de: "Surco".into(),
            a: "San Borja".into(),
            incidente: IncidenteId::nuevo(inc),
            termino,
        },
    }
}
#[test]
fn acuerdo_ajeno_sin_solicitud_o_sin_origen_no_amplia_el_puerto_de_rutas() {
    let (mapa, doctrina) = (mapa(), doctrina());
    let ctx = Contexto { mapa: &mapa, doctrina: &doctrina, ahora_s: 1.0 };
    let mut s = patrulla();
    assert!(s.manejar(&acuerdo("consenso", 1, "I-1"), &ctx).is_empty());
    s.manejar(
        &mensaje(1.0, Evento::IncidenteReportado { incidente: incidente("I-1", 4, "San Borja", 2) }),
        &ctx,
    );
    assert!(s.manejar(&acuerdo("otro", 1, "I-1"), &ctx).is_empty());
    assert!(s.manejar(&acuerdo("consenso", 0, "I-1"), &ctx).is_empty());
    assert!(s.manejar(&acuerdo("consenso", 1, "otro-incidente"), &ctx).is_empty());
    assert!(s.ruta(&mapa, NodoId(0), NodoId(4)).is_none());
    assert!(s.al_tick(&ctx).is_empty());
}
#[test]
fn se_consumen_solo_los_acuerdos_reales_correspondientes_y_no_se_reinicia_la_ruta() {
    let (mapa, doctrina) = (mapa(), doctrina());
    let ctx = Contexto { mapa: &mapa, doctrina: &doctrina, ahora_s: 1.0 };
    let mut s = patrulla();
    let reporte = mensaje(1.0, Evento::IncidenteReportado { incidente: incidente("I-1", 4, "San Borja", 2) });
    let solicitudes = s.manejar(&reporte, &ctx);
    let mut c = Consenso::nuevo(5, 42).con_flota(vec![unidad("SER-A", 0)]);
    c.manejar(&reporte, &ctx);
    let salidas = c.manejar(
        &Mensaje {
            t: 1.0,
            origen: "serenazgo".into(),
            evento: solicitudes.into_iter().find(|e| matches!(e, Evento::SolicitudCruce { .. })).unwrap(),
        },
        &ctx,
    );
    let real = Mensaje {
        t: 1.0,
        origen: c.id().0,
        evento: salidas.into_iter().find(|e| matches!(e, Evento::CruceAcordado { .. })).unwrap(),
    };
    s.manejar(&real, &ctx);
    let orden = mensaje(
        2.0,
        Evento::UnidadAsignada {
            unidad: UnidadId::nuevo("SER-A"),
            incidente: IncidenteId::nuevo("I-1"),
            plan_id: Some(PlanId(1)),
            destino: None,
            tipo_ambulancia: None,
        },
    );
    let salida = s.manejar(&orden, &Contexto { ahora_s: 2.0, ..ctx });
    assert!(salida.iter().any(|e| matches!(e, Evento::UnidadEn { .. })));
    assert!(s.manejar(&real, &ctx).is_empty());
    assert!(s.ruta(&mapa, NodoId(0), NodoId(4)).is_none());
    let llegada = s.al_tick(&Contexto { ahora_s: 10.0, ..ctx });
    assert!(llegada.iter().any(|e| matches!(e, Evento::UnidadEn { nodo: NodoId(4), restante_m: 0.0, .. })));
    assert!(s.finalizar_atencion(&UnidadId::nuevo("SER-A"), &IncidenteId::nuevo("I-1")));
    assert!(s.manejar(&orden, &Contexto { ahora_s: 11.0, ..ctx }).is_empty());
    assert!(s.manejar(&real, &ctx).is_empty());
}

#[test]
fn una_orden_vecina_no_ejecutable_deja_diagnostico_sin_movimiento() {
    let (mapa, doctrina) = (mapa(), doctrina());
    let ctx = Contexto { mapa: &mapa, doctrina: &doctrina, ahora_s: 1.0 };
    let mut s = patrulla();
    s.manejar(
        &mensaje(1.0, Evento::IncidenteReportado { incidente: incidente("I-1", 4, "San Borja", 1) }),
        &ctx,
    );
    let salida = s.manejar(
        &mensaje(
            2.0,
            Evento::UnidadAsignada {
                unidad: UnidadId::nuevo("SER-A"),
                incidente: IncidenteId::nuevo("I-1"),
                plan_id: Some(PlanId(1)),
                destino: None,
                tipo_ambulancia: None,
            },
        ),
        &Contexto { ahora_s: 2.0, ..ctx },
    );
    assert!(salida.is_empty());
    assert!(!s.ocupada(&UnidadId::nuevo("SER-A")));
    let aviso = s.ultimo_aviso().unwrap();
    assert_eq!(aviso.incidente.0, "I-1");
    assert!(aviso.causa.contains("cruce"));
}
