//! Criterios de aceptación de docs/agentes/E3-infraestructura.md y casos de robustez.
mod comun;
use agente_infraestructura::{auditar, CausaDePeso, Cierre, ErrorDeCalles, Novedad, RedVial};
use comun::{mapa, mapa_con_callejon, orden, ruta_para, Banco};
use lima_contratos::{AristaId, Emisor, Evento, Mensaje, NodoId, TipoUnidad};

fn cierre(vence_s: Option<f64>) -> Cierre {
    Cierre { emisor: Some(Emisor::Mml), motivo: "prueba".into(), vence_s }
}

#[test]
fn una_orden_de_cierre_publica_calle_cerrada_con_los_datos_del_emisor() {
    let mut banco = Banco::nuevo(mapa());
    let json = r#"{"ev":"OrdenCierre","arista":7,"motivo":"buzo en Av. Primavera","duracion_s":600,"emisor":"MML"}"#;
    let salida = banco.enviar(90.0, serde_json::from_str(json).unwrap());
    let esperado = r#"{"ev":"CalleCerrada","arista":7,"motivo":"buzo en Av. Primavera","emisor":"MML","latencia_s":45.0,"confiabilidad":0.9}"#;
    assert_eq!(salida, vec![serde_json::from_str::<Evento>(esperado).unwrap()]);
    assert_eq!(banco.cerradas(), vec![7]);
}

#[test]
fn al_reabrir_la_arista_recupera_su_peso_original_y_el_grafo_no_pierde_nada() {
    let mapa = mapa();
    let mut red = RedVial::desde_mapa(&mapa);
    let antes = red.instantanea();
    for a in &mapa.aristas {
        assert_eq!(red.cerrar(a.id, cierre(None)), Ok(Novedad::Cerrada));
    }
    assert_eq!(red.cerradas().len(), mapa.aristas.len());
    for a in &mapa.aristas {
        assert_eq!(red.reabrir(a.id), Ok(()));
        assert_eq!(red.calle(a.id).unwrap().peso_s(), a.costo_s());
    }
    assert_eq!(red.instantanea(), antes, "mismas aristas, mismos extremos, mismos pesos");
}

#[test]
fn un_cierre_con_duracion_se_reabre_solo_y_una_sola_vez() {
    let mut banco = Banco::nuevo(mapa());
    assert_eq!(banco.enviar(30.0, orden(7, Some(60.0), Emisor::Mml)).len(), 1);
    assert!(banco.tick(85.0).is_empty(), "todavía no vence");
    assert_eq!(banco.tick(90.0), vec![Evento::CalleReabierta { arista: AristaId(7) }]);
    assert!(banco.tick(95.0).is_empty(), "no se reabre dos veces");
    assert!(banco.cerradas().is_empty());
}

#[test]
fn un_cierre_sin_duracion_es_indefinido() {
    let mut banco = Banco::nuevo(mapa());
    banco.enviar(5.0, orden(8, None, Emisor::Atu));
    assert!((0..200).all(|k| banco.tick(f64::from(k) * 5.0).is_empty()));
    assert_eq!(banco.cerradas(), vec![8]);
}

#[test]
fn las_duraciones_invalidas_se_rechazan_sin_cerrar_la_calle() {
    for duracion in [0.0, -5.0, f64::NAN, f64::INFINITY] {
        let mut banco = Banco::nuevo(mapa());
        assert!(banco.enviar(10.0, orden(7, Some(duracion), Emisor::Mml)).is_empty(), "{duracion}");
        assert!(banco.cerradas().is_empty(), "{duracion}");
    }
}

#[test]
fn una_arista_inexistente_no_publica_nada_ni_rompe_el_agente() {
    let mut banco = Banco::nuevo(mapa());
    assert!(banco.enviar(10.0, orden(999, Some(60.0), Emisor::Pnp)).is_empty());
    assert_eq!(banco.enviar(11.0, orden(7, None, Emisor::Pnp)).len(), 1, "sigue atendiendo órdenes");
    let mut red = RedVial::desde_mapa(&mapa());
    assert_eq!(red.cerrar(AristaId(999), cierre(None)), Err(ErrorDeCalles::AristaInexistente(999)));
    assert_eq!(red.reabrir(AristaId(999)), Err(ErrorDeCalles::AristaInexistente(999)));
}

#[test]
fn un_cierre_repetido_no_repite_el_evento_y_gana_el_vencimiento_mas_largo() {
    let mut banco = Banco::nuevo(mapa());
    assert_eq!(banco.enviar(10.0, orden(7, Some(20.0), Emisor::Mml)).len(), 1);
    assert!(banco.enviar(12.0, orden(7, Some(60.0), Emisor::Atu)).is_empty(), "ya estaba cerrada");
    assert!(banco.enviar(12.0, orden(7, Some(60.0), Emisor::Atu)).is_empty(), "evento repetido");
    assert!(banco.tick(30.0).is_empty(), "la primera orden vencía en 30, la segunda en 72");
    assert_eq!(banco.tick(75.0).len(), 1);
    // Una orden indefinida sobre un cierre temporal lo vuelve indefinido.
    banco.enviar(80.0, orden(8, Some(10.0), Emisor::Mml));
    banco.enviar(81.0, orden(8, None, Emisor::Pnp));
    assert!(banco.tick(500.0).is_empty());
}

#[test]
fn reabrir_dos_veces_es_un_error_tipado() {
    let mut red = RedVial::desde_mapa(&mapa());
    red.cerrar(AristaId(7), cierre(None)).unwrap();
    assert_eq!(red.reabrir(AristaId(7)), Ok(()));
    assert_eq!(red.reabrir(AristaId(7)), Err(ErrorDeCalles::NoEstabaCerrada(7)));
}

#[test]
fn trafico_e_inundacion_se_combinan_sin_tocar_el_peso_base() {
    let mapa = mapa();
    let mut red = RedVial::desde_mapa(&mapa);
    let (arista, base) = (AristaId(7), mapa.aristas[7].costo_s());
    assert_eq!(red.ajustar_peso(arista, CausaDePeso::Trafico, 1.5), Ok(base * 1.5));
    assert_eq!(red.ajustar_peso(arista, CausaDePeso::Inundacion, 2.0), Ok(base * 1.5 * 2.0));
    assert_eq!(red.calle(arista).unwrap().peso_base_s(), base);
    // Baja el agua: queda solo el tráfico. Cerrar y reabrir no borra el recargo vigente.
    assert_eq!(red.ajustar_peso(arista, CausaDePeso::Inundacion, 1.0), Ok(base * 1.5));
    red.cerrar(arista, cierre(None)).unwrap();
    red.reabrir(arista).unwrap();
    assert_eq!(red.calle(arista).unwrap().peso_s(), base * 1.5);
    assert_eq!(red.ajustar_peso(arista, CausaDePeso::Trafico, 1.0), Ok(base));
    for invalido in [0.5, 0.0, -1.0, f64::NAN, f64::INFINITY] {
        assert!(matches!(
            red.ajustar_peso(arista, CausaDePeso::Trafico, invalido),
            Err(ErrorDeCalles::FactorInvalido(_))
        ));
    }
    assert_eq!(red.calle(arista).unwrap().peso_s(), base, "un factor inválido no cambia nada");
}

#[test]
fn los_pesos_vigentes_cambian_la_ruta_mas_rapida() {
    let mut red = RedVial::desde_mapa(&mapa_con_callejon());
    let directa = ruta_para(&red, TipoUnidad::Policia, NodoId(0), NodoId(2)).unwrap();
    assert_eq!(directa.nodos, vec![NodoId(0), NodoId(2)]);
    red.ajustar_peso(AristaId(2), CausaDePeso::Inundacion, 4.0).unwrap();
    let rodeo = ruta_para(&red, TipoUnidad::Policia, NodoId(0), NodoId(2)).unwrap();
    assert_eq!(rodeo.nodos, vec![NodoId(0), NodoId(1), NodoId(2)]);
    assert!(rodeo.costo_s > directa.costo_s);
}

#[test]
fn cerrar_la_unica_calle_deja_el_destino_inalcanzable_salvo_para_ambulancias_y_bomberos() {
    let mut red = RedVial::desde_mapa(&mapa_con_callejon());
    let abierta = ruta_para(&red, TipoUnidad::Policia, NodoId(0), NodoId(3)).unwrap();
    red.cerrar(AristaId(3), cierre(None)).unwrap();
    for no_exceptuada in [TipoUnidad::Policia, TipoUnidad::Serenazgo] {
        assert_eq!(ruta_para(&red, no_exceptuada, NodoId(0), NodoId(3)), None, "{no_exceptuada:?}");
        assert!(!red.transitable_para(AristaId(3), no_exceptuada));
    }
    for exceptuada in [TipoUnidad::Ambulancia, TipoUnidad::Bomberos] {
        assert_eq!(ruta_para(&red, exceptuada, NodoId(0), NodoId(3)), Some(abierta.clone()), "{exceptuada:?}");
        assert!(red.transitable_para(AristaId(3), exceptuada));
    }
    // El resto de la red sigue funcionando para todos.
    assert!(ruta_para(&red, TipoUnidad::Policia, NodoId(0), NodoId(2)).is_some());
    assert_eq!(ruta_para(&red, TipoUnidad::Policia, NodoId(0), NodoId(77)), None, "nodo inexistente");
}

#[test]
fn una_calle_cerrada_sin_orden_previa_es_un_error() {
    let m = |t: f64, evento: Evento| Mensaje { t, origen: "x".into(), evento };
    let cerrada = |arista: u32| Evento::CalleCerrada {
        arista: AristaId(arista),
        motivo: "x".into(),
        emisor: Emisor::Mml,
        latencia_s: 45.0,
        confiabilidad: 0.9,
    };
    let reabierta = |arista: u32| Evento::CalleReabierta { arista: AristaId(arista) };
    let bien = [m(1.0, orden(7, None, Emisor::Mml)), m(1.0, cerrada(7)), m(9.0, reabierta(7))];
    assert_eq!(auditar(&bien), Ok(()));
    assert_eq!(auditar(&[m(1.0, cerrada(7))]), Err(ErrorDeCalles::CierreSinOrden(7)));
    assert_eq!(
        auditar(&[m(1.0, orden(8, None, Emisor::Mml)), m(1.0, cerrada(7))]),
        Err(ErrorDeCalles::CierreSinOrden(7))
    );
    assert_eq!(auditar(&[m(1.0, reabierta(7))]), Err(ErrorDeCalles::ReaperturaSinCierre(7)));
}

#[test]
fn el_incidente_reportado_se_escucha_pero_no_publica_ni_cambia_calles() {
    let mut banco = Banco::nuevo(mapa());
    let json = r#"{"ev":"IncidenteReportado","id":"INC-1","tipo":"robo","nodo":1,"distrito":"Surco","gravedad":3,"nivel_emergencia":1}"#;
    assert!(banco.enviar(1.0, serde_json::from_str(json).unwrap()).is_empty());
    assert!(banco.cerradas().is_empty());
}
