mod comun;
use agente_admision::{Admision, CatalogoVias, DireccionConocida, ErrorAdmision, Extractores};
use comun::*;
use lima_contratos::*;
use std::sync::atomic::Ordering;
fn catalogo(m: &MapaDeLima) -> CatalogoVias {
    CatalogoVias::nuevo(
        m,
        vec![DireccionConocida { via: "Av. Primavera 2".into(), distrito: "Surco".into(), nodo: NodoId(2) }],
    )
    .unwrap()
}
#[test]
fn flujo_de_texto_resuelve_via_publica_una_vez_y_rechaza_id_repetido() {
    let (m, d) = (mapa(), doctrina());
    let c = catalogo(&m);
    let mut a = Admision::default();
    let l = llamada();
    let ctx = Contexto { mapa: &m, doctrina: &d, ahora_s: 0.0 };
    let p = Extractor::nuevo(vec![json().replace("\"nodo\":2", "\"nodo\":null")]);
    let alt = Extractor::nuevo(vec![]);
    let e = Extractores { principal: &p, alternativa: &alt, catalogo: &c };
    esperar(a.recibir_texto_localizado(&l, "incendio sintético en Av. Primavera 2", &e, &ctx)).unwrap();
    let ev = a.al_tick(&ctx);
    assert!(
        matches!(&ev[..],[Evento::IncidenteReportado{incidente}]if incidente.id==l.id&&incidente.nodo==NodoId(2)&&incidente.demanda.is_empty())
    );
    assert!(a.al_tick(&ctx).is_empty());
    assert_eq!(esperar(a.recibir_texto_localizado(&l, "texto", &e, &ctx)), Err(ErrorAdmision::Identificador));
    assert_eq!(p.llamadas.load(Ordering::SeqCst), 1);
    assert_eq!(alt.llamadas.load(Ordering::SeqCst), 0);
}
#[test]
fn alternativa_tras_fallo_o_ubicacion_inventada_no_multiplica_el_presupuesto() {
    let (m, d) = (mapa(), doctrina());
    let c = catalogo(&m);
    let ctx = Contexto { mapa: &m, doctrina: &d, ahora_s: 0.0 };
    for primer in ["{}".to_string(), json().replace("Av. Primavera 2", "desconocido")] {
        let mut a = Admision::default();
        let p = Extractor::nuevo(vec![primer]);
        let alt = Extractor::nuevo(vec![json()]);
        let e = Extractores { principal: &p, alternativa: &alt, catalogo: &c };
        esperar(a.recibir_texto_localizado(&llamada(), "incendio sintético", &e, &ctx)).unwrap();
        assert_eq!(p.llamadas.load(Ordering::SeqCst), 1);
        assert_eq!(alt.llamadas.load(Ordering::SeqCst), 1);
        assert!(matches!(&a.al_tick(&ctx)[..], [Evento::IncidenteReportado { .. }]));
    }
}
#[test]
fn agotamiento_descarta_pide_repetir_y_permita_reintentar_el_mismo_id() {
    let (m, d) = (mapa(), doctrina());
    let c = catalogo(&m);
    let ctx = Contexto { mapa: &m, doctrina: &d, ahora_s: 0.0 };
    let mut a = Admision::default();
    let p = Extractor::nuevo(vec![]);
    let alt = Extractor::nuevo(vec![]);
    let e = Extractores { principal: &p, alternativa: &alt, catalogo: &c };
    assert_eq!(
        esperar(a.recibir_texto_localizado(&llamada(), "texto", &e, &ctx)),
        Err(ErrorAdmision::Reintentos)
    );
    assert_eq!(p.llamadas.load(Ordering::SeqCst), 1);
    assert_eq!(alt.llamadas.load(Ordering::SeqCst), 2);
    assert!(matches!(&a.al_tick(&ctx)[..],[Evento::LlamadaDescartada{motivo}]if motivo.contains("repetir")));
    let p = Extractor::nuevo(vec![json()]);
    let e = Extractores { principal: &p, alternativa: &alt, catalogo: &c };
    esperar(a.recibir_texto_localizado(&llamada(), "texto corregido", &e, &ctx)).unwrap();
}
#[test]
fn falso_audio_invalido_y_texto_excesivo_no_consumen_modelos() {
    let (m, d) = (mapa(), doctrina());
    let c = catalogo(&m);
    let ctx = Contexto { mapa: &m, doctrina: &d, ahora_s: 0.0 };
    let p = Extractor::nuevo(vec![]);
    let alt = Extractor::nuevo(vec![]);
    let voz = Voz::default();
    let e = Extractores { principal: &p, alternativa: &alt, catalogo: &c };
    let mut a = Admision::default();
    let mut l = llamada();
    l.falsa_confirmada = true;
    esperar(a.recibir_audio_localizado(&l, b"no es WAV", &voz, &e, &ctx)).unwrap();
    assert!(matches!(&a.al_tick(&ctx)[..], [Evento::LlamadaDescartada { .. }]));
    let mut a = Admision::default();
    assert_eq!(
        esperar(a.recibir_audio_localizado(&llamada(), b"no es WAV", &voz, &e, &ctx)),
        Err(ErrorAdmision::Audio)
    );
    assert!(esperar(a.recibir_texto_localizado(&llamada(), &"x".repeat(8193), &e, &ctx)).is_err());
    assert_eq!(voz.llamadas.load(Ordering::SeqCst), 0);
    assert_eq!(p.llamadas.load(Ordering::SeqCst), 0);
    assert_eq!(alt.llamadas.load(Ordering::SeqCst), 0);
}
#[test]
fn audio_con_puerto_sintetico_recorrer_geolocalizacion_no_acredita_wer() {
    let (m, d) = (mapa(), doctrina());
    let c = catalogo(&m);
    let ctx = Contexto { mapa: &m, doctrina: &d, ahora_s: 0.0 };
    let mut a = Admision::default();
    let p = Extractor::nuevo(vec![json().replace("\"nodo\":2", "\"nodo\":null")]);
    let alt = Extractor::nuevo(vec![]);
    let voz = Voz::default();
    let e = Extractores { principal: &p, alternativa: &alt, catalogo: &c };
    esperar(a.recibir_audio_localizado(&llamada(), &audio(), &voz, &e, &ctx)).unwrap();
    assert_eq!(voz.llamadas.load(Ordering::SeqCst), 1);
    assert!(matches!(&a.al_tick(&ctx)[..], [Evento::IncidenteReportado { .. }]));
}
