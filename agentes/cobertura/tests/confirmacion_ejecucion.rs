mod comun;
use agente_cobertura::Cobertura;
use comun::*;
use lima_contratos::*;

#[test]
fn orden_sin_gps_y_latido_estacionario_no_liberan_otra_preseleccion() {
    let (mapa, doctrina) = (mapa(3), doctrina());
    let ctx = Contexto { mapa: &mapa, doctrina: &doctrina, ahora_s: 0.0 };
    let mut c = Cobertura::configurada(mapa.clone(), flota(2), vec![sector(3)]).unwrap();
    let i = Incidente {
        id: IncidenteId::nuevo("I-1"),
        tipo: Tipo::Rina,
        nodo: NodoId(2),
        distrito: "Surco".into(),
        gravedad: 2,
        nivel_emergencia: 1,
        codigo_incendio: None,
        triaje: None,
        heridos: 0,
        demanda: Demanda::new(),
    };
    c.manejar(&mensaje(Evento::IncidenteReportado { incidente: i }), &ctx);
    c.manejar(
        &mensaje(Evento::PatrullaAsignada {
            unidad: UnidadId::nuevo("SER-01"),
            incidente: IncidenteId::nuevo("I-1"),
        }),
        &ctx,
    );
    c.manejar(
        &mensaje(Evento::UnidadAsignada {
            unidad: UnidadId::nuevo("SER-00"),
            incidente: IncidenteId::nuevo("I-1"),
            plan_id: Some(PlanId(1)),
            destino: None,
            tipo_ambulancia: None,
        }),
        &ctx,
    );
    assert!(c.ultimo_plan().unwrap().patrullas.is_empty());
    c.manejar(
        &mensaje(Evento::UnidadEn { unidad: UnidadId::nuevo("SER-00"), nodo: NodoId(0), restante_m: 0.0 }),
        &ctx,
    );
    assert!(
        c.ultimo_plan().unwrap().patrullas.is_empty(),
        "un latido fuera del destino no es acuse de ejecución"
    );
    c.manejar(
        &mensaje(Evento::UnidadEn { unidad: UnidadId::nuevo("SER-00"), nodo: NodoId(0), restante_m: 10.0 }),
        &ctx,
    );
    assert!(c.ultimo_plan().unwrap().patrullas.iter().all(|p| p.unidad.0 == "SER-01"));
    assert!(!c.ultimo_plan().unwrap().patrullas.is_empty());
}

#[test]
fn ruta_de_distancia_cero_se_confirma_solo_al_ver_el_gps_en_el_destino_conocido() {
    let (mapa, doctrina) = (mapa(3), doctrina());
    let ctx = Contexto { mapa: &mapa, doctrina: &doctrina, ahora_s: 0.0 };
    let mut c = Cobertura::configurada(mapa.clone(), flota(2), vec![sector(3)]).unwrap();
    let i = Incidente {
        id: IncidenteId::nuevo("I-1"),
        tipo: Tipo::Rina,
        nodo: NodoId(0),
        distrito: "Surco".into(),
        gravedad: 2,
        nivel_emergencia: 1,
        codigo_incendio: None,
        triaje: None,
        heridos: 0,
        demanda: Demanda::new(),
    };
    c.manejar(&mensaje(Evento::IncidenteReportado { incidente: i }), &ctx);
    c.manejar(
        &mensaje(Evento::PatrullaAsignada {
            unidad: UnidadId::nuevo("SER-01"),
            incidente: IncidenteId::nuevo("I-1"),
        }),
        &ctx,
    );
    c.manejar(
        &mensaje(Evento::UnidadAsignada {
            unidad: UnidadId::nuevo("SER-00"),
            incidente: IncidenteId::nuevo("I-1"),
            plan_id: Some(PlanId(1)),
            destino: None,
            tipo_ambulancia: None,
        }),
        &ctx,
    );
    c.manejar(
        &mensaje(Evento::UnidadEn { unidad: UnidadId::nuevo("SER-00"), nodo: NodoId(0), restante_m: 0.0 }),
        &ctx,
    );
    assert!(c.ultimo_plan().unwrap().patrullas.iter().any(|p| p.unidad.0 == "SER-01"));
}
