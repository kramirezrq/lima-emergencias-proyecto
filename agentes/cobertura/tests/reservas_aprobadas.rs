mod comun;
use agente_cobertura::Cobertura;
use comun::*;
use lima_contratos::*;

fn sugerir(unidad: &str, incidente: &str) -> Mensaje {
    mensaje(Evento::PatrullaAsignada {
        unidad: UnidadId::nuevo(unidad),
        incidente: IncidenteId::nuevo(incidente),
    })
}
fn confirmar(unidad: &str, incidente: &str) -> Mensaje {
    mensaje(Evento::UnidadAsignada {
        unidad: UnidadId::nuevo(unidad),
        incidente: IncidenteId::nuevo(incidente),
        plan_id: Some(PlanId(1)),
        destino: None,
        tipo_ambulancia: None,
    })
}

#[test]
fn orden_descarta_sugerencia_sobrante_y_la_tardia_no_vuelve_a_bloquear() {
    let (mapa, doctrina) = (mapa(3), doctrina());
    let mut c = Cobertura::configurada(mapa.clone(), flota(2), vec![sector(3)]).unwrap();
    let ctx = Contexto { mapa: &mapa, doctrina: &doctrina, ahora_s: 0.0 };
    c.al_tick(&ctx);
    c.manejar(&sugerir("SER-01", "I-1"), &ctx);
    confirmar_ejecucion(&mut c, "SER-00", "I-1", &ctx);
    assert_eq!(c.ultimo_plan().unwrap().patrullas[0].unidad, UnidadId::nuevo("SER-01"));
    assert!(c.manejar(&sugerir("SER-01", "I-1"), &ctx).is_empty());
    assert_eq!(c.ultimo_plan().unwrap().patrullas[0].unidad, UnidadId::nuevo("SER-01"));
    confirmar_ejecucion(&mut c, "SER-01", "I-2", &ctx);
    assert!(c.ultimo_plan().unwrap().patrullas.is_empty());
    assert!(!c.liberar(&UnidadId::nuevo("SER-01"), &IncidenteId::nuevo("I-1")));
    assert!(c.liberar(&UnidadId::nuevo("SER-01"), &IncidenteId::nuevo("I-2")));
}

#[test]
fn orden_cambia_sugerencia_pero_no_una_reserva_ya_confirmada() {
    let (mapa, doctrina) = (mapa(3), doctrina());
    let mut c = Cobertura::configurada(mapa.clone(), flota(1), vec![sector(3)]).unwrap();
    let ctx = Contexto { mapa: &mapa, doctrina: &doctrina, ahora_s: 0.0 };
    c.manejar(&sugerir("SER-00", "I-1"), &ctx);
    confirmar_ejecucion(&mut c, "SER-00", "I-2", &ctx);
    assert!(c.manejar(&confirmar("SER-00", "I-1"), &ctx).is_empty());
    assert!(!c.liberar(&UnidadId::nuevo("SER-00"), &IncidenteId::nuevo("I-1")));
    assert!(c.liberar(&UnidadId::nuevo("SER-00"), &IncidenteId::nuevo("I-2")));
}

#[test]
fn una_pareja_descartada_como_sugerencia_si_puede_recibir_una_orden_posterior() {
    let (mapa, doctrina) = (mapa(3), doctrina());
    let mut c = Cobertura::configurada(mapa.clone(), flota(2), vec![sector(3)]).unwrap();
    let ctx = Contexto { mapa: &mapa, doctrina: &doctrina, ahora_s: 0.0 };
    c.manejar(&sugerir("SER-01", "I-1"), &ctx);
    confirmar_ejecucion(&mut c, "SER-00", "I-1", &ctx);
    confirmar_ejecucion(&mut c, "SER-01", "I-1", &ctx);
    assert!(c.ultimo_plan().unwrap().patrullas.is_empty());
    assert!(c.liberar(&UnidadId::nuevo("SER-01"), &IncidenteId::nuevo("I-1")));
}

#[test]
fn doctrina_sin_aprobacion_hace_firme_la_salida_local_y_no_permite_preemptarla() {
    let (mapa, mut doctrina) = (mapa(3), doctrina());
    doctrina.reglas.requiere_aprobacion = false;
    let mut c = Cobertura::configurada(mapa.clone(), flota(1), vec![sector(3)]).unwrap();
    let ctx = Contexto { mapa: &mapa, doctrina: &doctrina, ahora_s: 0.0 };
    c.manejar(&sugerir("SER-00", "I-1"), &ctx);
    assert!(c.manejar(&confirmar("SER-00", "I-2"), &ctx).is_empty());
    assert!(!c.liberar(&UnidadId::nuevo("SER-00"), &IncidenteId::nuevo("I-2")));
    assert!(c.liberar(&UnidadId::nuevo("SER-00"), &IncidenteId::nuevo("I-1")));
}

// El evento de orden no demuestra ejecución: estos fixtures añaden el acuse GPS explícito.
fn confirmar_ejecucion(c: &mut Cobertura, unidad: &str, incidente: &str, ctx: &Contexto) {
    c.manejar(&confirmar(unidad, incidente), ctx);
    for restante_m in [1.0, 0.0] {
        c.manejar(
            &mensaje(Evento::UnidadEn { unidad: UnidadId::nuevo(unidad), nodo: NodoId(0), restante_m }),
            ctx,
        );
    }
}
