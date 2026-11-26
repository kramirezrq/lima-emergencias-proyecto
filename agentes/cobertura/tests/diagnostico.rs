use agente_cobertura::Cobertura;
use lima_contratos::{mapa::Zona, puertos::CoberturaPreventiva, *};
use lima_simulador::Simulador;

fn mapa() -> MapaDeLima {
    MapaDeLima::desde_json(include_str!("../../../datos/mapa_ejemplo.json")).unwrap()
}
fn doctrina() -> Doctrina {
    Doctrina::desde_json(include_str!("../../../datos/doctrina.json")).unwrap()
}
fn unidad(id: &str, nodo: u32) -> Unidad {
    Unidad {
        id: UnidadId::nuevo(id),
        nodo: NodoId(nodo),
        tipo: TipoUnidad::Serenazgo,
        distrito: "Surco".into(),
        tipo_ambulancia: None,
    }
}
fn gps(id: &str, nodo: u32, restante_m: f64) -> Mensaje {
    Mensaje {
        t: 1.0,
        origen: "prueba".into(),
        evento: Evento::UnidadEn { unidad: UnidadId::nuevo(id), nodo: NodoId(nodo), restante_m },
    }
}

#[test]
fn cobertura_no_inventa_flota_ni_puntos_cercanos_como_cubiertos() {
    let (mapa, doctrina) = (mapa(), doctrina());
    let ctx = Contexto { mapa: &mapa, doctrina: &doctrina, ahora_s: 0.0 };
    let inicial = Cobertura::default().al_tick(&ctx);
    assert_eq!(inicial, vec![Evento::Cobertura { puntos: Vec::new(), zonas_cubiertas: 0, tmax_s: 600.0 }]);
    let puntos = Cobertura::con_unidades(vec![unidad("SER-1", 0)]).al_tick(&ctx);
    assert_eq!(
        puntos,
        vec![Evento::Cobertura { puntos: vec![NodoId(0)], zonas_cubiertas: 1, tmax_s: 600.0 }]
    );
}

#[test]
fn simulador_real_recalcula_al_recibir_gps_y_no_hace_bucle() {
    let (mapa, doctrina) = (mapa(), doctrina());
    let mut sim = Simulador::nuevo(&mapa, &doctrina, 1.0, 5.0);
    sim.registrar(Box::new(Cobertura::con_unidades(vec![unidad("SER-1", 0)])));
    sim.inyectar(gps("SER-1", 2, 0.0));
    let eventos = sim.ejecutar().unwrap();
    let coberturas: Vec<_> = eventos
        .iter()
        .filter_map(|m| match &m.evento {
            Evento::Cobertura { puntos, zonas_cubiertas, .. } => Some((puntos.clone(), *zonas_cubiertas)),
            _ => None,
        })
        .collect();
    assert_eq!(coberturas, vec![(vec![NodoId(0)], 1), (vec![NodoId(2)], 1)]);
}

#[test]
fn no_acepta_posicion_de_unidad_desconocida_ni_nodo_inexistente() {
    let (mapa, doctrina) = (mapa(), doctrina());
    let ctx = Contexto { mapa: &mapa, doctrina: &doctrina, ahora_s: 0.0 };
    let mut agente = Cobertura::con_unidades(vec![unidad("SER-1", 0)]);
    assert!(agente.manejar(&gps("OTRA", 2, 0.0), &ctx).is_empty());
    assert!(agente.manejar(&gps("SER-1", 900, 0.0), &ctx).is_empty());
    for distancia in [f64::NAN, -1.0, f64::INFINITY] {
        assert!(agente.manejar(&gps("SER-1", 2, distancia), &ctx).is_empty());
    }
    assert!(
        matches!(&agente.al_tick(&ctx)[0], Evento::Cobertura { puntos, .. } if *puntos == vec![NodoId(0)])
    );
}

#[test]
fn umbral_sale_de_doctrina_y_se_puede_elegir_el_tipo() {
    let (mapa, mut doctrina) = (mapa(), doctrina());
    doctrina.tiempo_max_respuesta_s.insert(Tipo::Robo, 77);
    let ctx = Contexto { mapa: &mapa, doctrina: &doctrina, ahora_s: 0.0 };
    assert!(matches!(
        Cobertura::default().para_tipo(Tipo::Robo).al_tick(&ctx)[0],
        Evento::Cobertura { tmax_s: 77.0, .. }
    ));
}

#[test]
fn posiciones_duplicadas_no_duplican_puntos_y_no_usa_otros_tipos() {
    let mapa = mapa();
    let mut unidades = vec![unidad("SER-2", 0), unidad("SER-1", 0), unidad("AMB-1", 2)];
    unidades[2].tipo = TipoUnidad::Ambulancia;
    let mut agente = Cobertura::con_unidades(unidades.clone());
    unidades.reverse();
    let mut inverso = Cobertura::con_unidades(unidades);
    let doctrina = doctrina();
    let ctx = Contexto { mapa: &mapa, doctrina: &doctrina, ahora_s: 0.0 };
    assert_eq!(agente.al_tick(&ctx), inverso.al_tick(&ctx));
    assert!(agente.al_tick(&ctx).is_empty());
}

#[test]
fn puerto_hito_uno_devuelve_solo_presencia_actual_no_reubicacion_greedy() {
    let zonas = vec![Zona { id: ZonaId(1), nodo: NodoId(2), distrito: "Surco".into() }];
    let unidades = vec![unidad("SER-1", 0), unidad("SER-2", 2)];
    let puntos = Cobertura::default().cubrir(&zonas, &unidades, 600.0);
    assert_eq!(puntos, vec![Patrulla { unidad: UnidadId::nuevo("SER-2"), nodo: NodoId(2) }]);
    assert!(Cobertura::default().cubrir(&zonas, &unidades, f64::NAN).is_empty());
}

#[test]
fn conserva_las_suscripciones_y_no_escucha_su_propia_salida() {
    let agente = Cobertura::default();
    assert!(agente.escucha(&gps("SER-1", 0, 0.0).evento));
    let entrada: Evento = serde_json::from_str(r#"{"ev":"IncidenteReportado","id":"INC-1","tipo":"robo","nodo":1,"distrito":"Surco","gravedad":3,"nivel_emergencia":1}"#).unwrap();
    assert!(agente.escucha(&entrada));
    assert!(!agente.escucha(&Evento::Cobertura { puntos: vec![], zonas_cubiertas: 0, tmax_s: 600.0 }));
}

#[test]
fn patrulla_en_recorrido_deja_un_hueco_hasta_que_reporta_llegada() {
    let (mapa, doctrina) = (mapa(), doctrina());
    let ctx = Contexto { mapa: &mapa, doctrina: &doctrina, ahora_s: 0.0 };
    let mut agente = Cobertura::con_unidades(vec![unidad("SER-1", 0)]);
    assert!(matches!(agente.al_tick(&ctx)[0], Evento::Cobertura { zonas_cubiertas: 1, .. }));
    assert_eq!(
        agente.manejar(&gps("SER-1", 0, 100.0), &ctx),
        vec![Evento::Cobertura { puntos: vec![], zonas_cubiertas: 0, tmax_s: 600.0 }]
    );
    assert!(matches!(
        agente.manejar(&gps("SER-1", 2, 0.0), &ctx)[0],
        Evento::Cobertura { zonas_cubiertas: 1, .. }
    ));
}
