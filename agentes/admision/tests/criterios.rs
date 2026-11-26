mod comun;
use agente_admision::{Admision, ErrorAdmision};
use comun::*;
use lima_contratos::*;
use std::sync::atomic::Ordering;

#[test]
fn criterios_de_aceptacion_reintenta_json_dos_veces_y_publica_una_sola_vez() {
    let (mapa, doctrina) = (mapa(), doctrina());
    let ctx = Contexto { mapa: &mapa, doctrina: &doctrina, ahora_s: 0.0 };
    let voz = Voz::default();
    let extraer = Extractor::nuevo(vec!["no json".into(), "{}".into(), json()]);
    let mut agente = Admision::default();
    esperar(agente.recibir_audio(&llamada(), &audio(), &voz, &extraer, &ctx)).unwrap();
    assert_eq!(extraer.llamadas.load(Ordering::SeqCst), 3);
    assert_eq!(voz.llamadas.load(Ordering::SeqCst), 1);
    let salida = agente.al_tick(&ctx);
    assert_eq!(salida.len(), 1);
    assert!(
        matches!(&salida[0],Evento::IncidenteReportado { incidente } if incidente.heridos==2 && incidente.nodo==NodoId(2) && incidente.demanda.is_empty())
    );
    assert!(agente.al_tick(&ctx).is_empty());
    assert_eq!(
        esperar(agente.recibir_audio(&llamada(), &audio(), &voz, &extraer, &ctx)),
        Err(ErrorAdmision::Identificador)
    );
}

#[test]
fn tres_respuestas_invalidas_piden_repetir_sin_incidente_y_permiten_reintentar_la_llamada() {
    let (mapa, doctrina) = (mapa(), doctrina());
    let ctx = Contexto { mapa: &mapa, doctrina: &doctrina, ahora_s: 0.0 };
    let mut agente = Admision::default();
    let extraer = Extractor::nuevo(vec!["{}".into(); 3]);
    assert_eq!(
        esperar(agente.recibir_audio(&llamada(), &audio(), &Voz::default(), &extraer, &ctx)),
        Err(ErrorAdmision::Reintentos)
    );
    assert_eq!(extraer.llamadas.load(Ordering::SeqCst), 3);
    let salida = agente.al_tick(&ctx);
    assert_eq!(salida.len(), 1);
    assert!(
        matches!(&salida[0],Evento::LlamadaDescartada { motivo } if motivo.starts_with("repetir llamada:"))
    );
    agente.admitir_borrador(&llamada(), borrador(), &ctx).unwrap();
    assert!(matches!(agente.al_tick(&ctx)[0], Evento::IncidenteReportado { .. }));
}

#[test]
fn falsa_confirmada_no_llama_a_los_servicios_ni_crea_incidente() {
    let (mapa, doctrina) = (mapa(), doctrina());
    let ctx = Contexto { mapa: &mapa, doctrina: &doctrina, ahora_s: 0.0 };
    let mut llamada = llamada();
    llamada.falsa_confirmada = true;
    let (voz, extraer) = (Voz::default(), Extractor::nuevo(vec![json()]));
    let mut agente = Admision::default();
    esperar(agente.recibir_audio(&llamada, &[], &voz, &extraer, &ctx)).unwrap();
    assert_eq!(voz.llamadas.load(Ordering::SeqCst), 0);
    assert_eq!(extraer.llamadas.load(Ordering::SeqCst), 0);
    assert!(
        matches!(&agente.al_tick(&ctx)[0],Evento::LlamadaDescartada { motivo } if motivo.contains("falsa confirmada"))
    );
}

#[test]
fn sin_nodo_o_nodo_inexistente_nunca_llegan_como_incidente() {
    let (mapa, doctrina) = (mapa(), doctrina());
    let ctx = Contexto { mapa: &mapa, doctrina: &doctrina, ahora_s: 0.0 };
    for nodo in [None, Some(NodoId(99_999))] {
        let mut b = borrador();
        b.nodo = nodo;
        let mut agente = Admision::default();
        assert_eq!(agente.admitir_borrador(&llamada(), b, &ctx), Err(ErrorAdmision::Nodo));
        assert!(agente.al_tick(&ctx).is_empty());
    }
}

#[test]
fn no_escucha_ni_consume_el_resultado_pendiente_por_eventos_del_bus() {
    let (mapa, doctrina) = (mapa(), doctrina());
    let ctx = Contexto { mapa: &mapa, doctrina: &doctrina, ahora_s: 0.0 };
    let mut agente = Admision::default();
    agente.admitir_borrador(&llamada(), borrador(), &ctx).unwrap();
    let evento = Evento::IncidenteReportado {
        incidente: Incidente {
            id: IncidenteId::nuevo("OTRO"),
            tipo: Tipo::Rina,
            nodo: NodoId(0),
            distrito: "Surco".into(),
            gravedad: 1,
            nivel_emergencia: 1,
            codigo_incendio: None,
            triaje: None,
            heridos: 0,
            demanda: Demanda::new(),
        },
    };
    assert!(!agente.escucha(&evento));
    assert!(agente.manejar(&Mensaje { t: 0.0, origen: "bus".into(), evento }, &ctx).is_empty());
    assert_eq!(agente.al_tick(&ctx).len(), 1);
}
