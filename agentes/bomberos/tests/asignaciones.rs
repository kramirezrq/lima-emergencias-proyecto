mod comun;
use agente_bomberos::ErrorBomberos;
use comun::*;
use lima_contratos::*;

#[test]
fn unidad_no_aparece_en_dos_incidentes_y_duplicado_no_reinicia_el_viaje() {
    let (mapa, doctrina) = (mapa(), doctrina());
    let mut miembros = agentes(1);
    let ctx = Contexto { mapa: &mapa, doctrina: &doctrina, ahora_s: 0.0 };
    enviar(&mut miembros, &orden(0.0, "BOM-000", "INC-1"), &ctx);
    let despues = Contexto { ahora_s: 10.0, ..ctx };
    let avance = tick(&mut miembros, &despues);
    assert!(avance.iter().any(|e| matches!(e, Evento::UnidadEn { restante_m, .. } if *restante_m > 0.0)));
    assert!(enviar(&mut miembros, &orden(10.0, "BOM-000", "INC-1"), &despues).is_empty());
    enviar(&mut miembros, &orden(10.0, "BOM-000", "INC-2"), &despues);
    let unidad = miembros.iter().find(|a| a.unidad_id().is_some()).unwrap();
    assert!(matches!(unidad.ultimo_error(), Some(ErrorBomberos::UnidadOcupada(_))));
    assert_eq!(
        unidad.estado_flota().unwrap().ocupadas,
        vec![(UnidadId::nuevo("BOM-000"), IncidenteId::nuevo("INC-1"))]
    );
    let llegada = tick(&mut miembros, &Contexto { ahora_s: 70.0, ..ctx });
    assert!(llegada.iter().any(|e| matches!(e, Evento::UnidadEn { nodo: NodoId(2), restante_m: 0.0, .. })));
}

#[test]
fn llegada_no_libera_ni_el_fin_de_otro_incidente_y_el_mismo_servicio_no_se_reabre() {
    let (mapa, doctrina) = (mapa(), doctrina());
    let mut miembros = agentes(1);
    let ctx = Contexto { mapa: &mapa, doctrina: &doctrina, ahora_s: 0.0 };
    enviar(&mut miembros, &orden(0.0, "BOM-000", "INC-1"), &ctx);
    assert!(!miembros[0].finalizar_atencion(&IncidenteId::nuevo("INC-1")).unwrap());
    tick(&mut miembros, &Contexto { ahora_s: 70.0, ..ctx });
    assert!(!miembros[0].finalizar_atencion(&IncidenteId::nuevo("INC-2")).unwrap());
    assert!(miembros[0].finalizar_atencion(&IncidenteId::nuevo("INC-1")).unwrap());
    assert!(miembros[0].estado_flota().unwrap().ocupadas.is_empty());
    assert!(enviar(&mut miembros, &orden(71.0, "BOM-000", "INC-1"), &Contexto { ahora_s: 71.0, ..ctx })
        .is_empty());
    assert!(enviar(&mut miembros, &orden(72.0, "BOM-000", "INC-2"), &Contexto { ahora_s: 72.0, ..ctx })
        .iter()
        .any(|e| matches!(e, Evento::UnidadEn { .. })));
}

#[test]
fn cierre_y_reapertura_no_cambian_el_camino_ni_reinician_el_reloj() {
    let (mut mapa, doctrina) = (mapa(), doctrina());
    mapa.aristas.iter_mut().for_each(|a| a.abierta = false);
    let ctx = Contexto { mapa: &mapa, doctrina: &doctrina, ahora_s: 0.0 };
    let mut miembros = agentes(1);
    enviar(&mut miembros, &orden(0.0, "BOM-000", "INC-1"), &ctx);
    let cierre = Mensaje {
        t: 10.0,
        origen: "infraestructura".into(),
        evento: Evento::CalleCerrada {
            arista: AristaId(0),
            motivo: "cierre".into(),
            emisor: Emisor::Mml,
            latencia_s: 0.0,
            confiabilidad: 1.0,
        },
    };
    assert!(enviar(&mut miembros, &cierre, &Contexto { ahora_s: 10.0, ..ctx }).is_empty());
    let reabrir = Mensaje { t: 11.0, evento: Evento::CalleReabierta { arista: AristaId(0) }, ..cierre };
    assert!(enviar(&mut miembros, &reabrir, &Contexto { ahora_s: 11.0, ..ctx }).is_empty());
    let llegada = tick(&mut miembros, &Contexto { ahora_s: 69.0, ..ctx });
    assert!(llegada.iter().any(|e| matches!(e, Evento::UnidadEn { nodo: NodoId(2), restante_m: 0.0, .. })));
}

#[test]
fn incidente_desconocido_o_sin_camino_no_se_disfraza_de_averia() {
    let (mut mapa, doctrina) = (mapa(), doctrina());
    let mut miembros = agentes(1);
    mapa.aristas.clear();
    let ctx = Contexto { mapa: &mapa, doctrina: &doctrina, ahora_s: 0.0 };
    assert!(enviar(&mut miembros, &orden(0.0, "BOM-000", "NO-REGISTRADO"), &ctx).is_empty());
    assert!(matches!(miembros[0].ultimo_error(), Some(ErrorBomberos::IncidenteDesconocido(_))));
    assert!(enviar(&mut miembros, &orden(0.0, "BOM-000", "INC-1"), &ctx).is_empty());
    assert!(matches!(miembros[0].ultimo_error(), Some(ErrorBomberos::SinRuta)));
    assert!(miembros[0].estado_flota().unwrap().ocupadas.is_empty());
}
