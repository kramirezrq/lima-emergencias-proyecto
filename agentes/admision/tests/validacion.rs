mod comun;
use agente_admision::{Admision, ErrorAdmision};
use comun::*;
use lima_contratos::*;
use std::sync::atomic::Ordering;

#[test]
fn limites_de_gravedad_emergencia_y_via_no_se_corrigen_en_silencio() {
    let (mapa, doctrina) = (mapa(), doctrina());
    let ctx = Contexto { mapa: &mapa, doctrina: &doctrina, ahora_s: 0.0 };
    for caso in 0..5 {
        let mut b = borrador();
        match caso {
            0 => b.gravedad = 0,
            1 => b.gravedad = 6,
            2 => b.nivel_emergencia = 0,
            3 => b.nivel_emergencia = ctx.doctrina.reglas.nivel_emergencia_max_simulado + 1,
            _ => b.via = " ".into(),
        }
        let mut a = Admision::default();
        assert_eq!(a.admitir_borrador(&llamada(), b, &ctx), Err(ErrorAdmision::Datos));
        assert!(a.al_tick(&ctx).is_empty());
    }
}

#[test]
fn distrito_e_identificador_son_confirmados_no_inventados() {
    let (mapa, doctrina) = (mapa(), doctrina());
    let ctx = Contexto { mapa: &mapa, doctrina: &doctrina, ahora_s: 0.0 };
    for valor in ["", "Distrito inexistente"] {
        let mut l = llamada();
        l.distrito = valor.into();
        let mut a = Admision::default();
        assert_eq!(a.admitir_borrador(&l, borrador(), &ctx), Err(ErrorAdmision::Distrito));
    }
    let mut l = llamada();
    l.id = IncidenteId::nuevo(" ");
    assert_eq!(Admision::default().admitir_borrador(&l, borrador(), &ctx), Err(ErrorAdmision::Identificador));
}

#[test]
fn todos_los_tipos_validos_de_doctrina_conservan_su_identidad_y_demanda_vacia() {
    let (mapa, doctrina) = (mapa(), doctrina());
    let ctx = Contexto { mapa: &mapa, doctrina: &doctrina, ahora_s: 0.0 };
    for tipo in Tipo::TODOS {
        let mut a = Admision::default();
        let mut b = borrador();
        b.tipo = tipo;
        a.admitir_borrador(&llamada(), b, &ctx).unwrap();
        assert!(matches!(&a.al_tick(&ctx)[0],Evento::IncidenteReportado{incidente}
            if incidente.tipo==tipo && incidente.demanda.is_empty() && incidente.codigo_incendio.is_none()));
    }
}

#[test]
fn json_semanticamente_invalido_se_reintenta_y_no_consume_el_id() {
    let (mapa, doctrina) = (mapa(), doctrina());
    let ctx = Contexto { mapa: &mapa, doctrina: &doctrina, ahora_s: 0.0 };
    let sin_ubicacion = json().replace("Av. Primavera 2", "via desconocida");
    let extractor = Extractor::nuevo(vec![sin_ubicacion, json()]);
    let mut a = Admision::default();
    esperar(a.recibir_audio(&llamada(), &audio(), &Voz::default(), &extractor, &ctx)).unwrap();
    assert_eq!(extractor.llamadas.load(Ordering::SeqCst), 2);
    assert_eq!(a.al_tick(&ctx).len(), 1);
}

#[test]
fn fallo_o_vacio_de_transcripcion_pide_repetir_y_no_llama_al_extractor() {
    let (mapa, doctrina) = (mapa(), doctrina());
    let ctx = Contexto { mapa: &mapa, doctrina: &doctrina, ahora_s: 0.0 };
    for fallar in [false, true] {
        let voz = Voz { texto: String::new(), fallar, ..Voz::default() };
        let extractor = Extractor::nuevo(vec![json()]);
        let mut a = Admision::default();
        assert_eq!(
            esperar(a.recibir_audio(&llamada(), &audio(), &voz, &extractor, &ctx)),
            Err(ErrorAdmision::Transcripcion)
        );
        assert_eq!(extractor.llamadas.load(Ordering::SeqCst), 0);
        assert!(matches!(&a.al_tick(&ctx)[0],Evento::LlamadaDescartada{motivo}if motivo.contains("repetir")));
    }
}
