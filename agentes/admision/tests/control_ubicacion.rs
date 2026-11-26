mod comun;
use agente_admision::Admision;
use comun::*;
use lima_contratos::*;
fn ejecutar(via: &str, nodo: Option<u32>) -> bool {
    let (m, d) = (mapa(), doctrina());
    let ctx = Contexto { mapa: &m, doctrina: &d, ahora_s: 0.0 };
    let b=serde_json::json!({"tipo":"incendio","via":via,"nodo":nodo,"gravedad":4,"nivel_emergencia":1,"heridos":0}).to_string();
    let ex = Extractor::nuevo(vec![b; 3]);
    let mut a = Admision::default();
    let r = esperar(a.recibir_audio(&llamada(), &audio(), &Voz::default(), &ex, &ctx));
    let eventos = a.al_tick(&ctx);
    r.is_ok() && eventos.iter().any(|e| matches!(e, Evento::IncidenteReportado { .. }))
}
#[test]
fn control_positivo_con_via_y_nodo_confirmados() {
    assert!(ejecutar("Av. Primavera 2", Some(2)));
}
#[test]
fn via_inventada_con_nodo_existente_no_cruza_la_entrada_de_audio() {
    assert!(!ejecutar("via inexistente", Some(2)));
}
#[test]
fn via_confirmada_se_resuelve_sin_nodo_inventado_por_el_modelo() {
    assert!(ejecutar("Av. Primavera 2", None));
}
#[test]
fn nodo_global_valido_pero_contradictorio_con_la_via_no_cruza() {
    assert!(!ejecutar("Av. Primavera 2", Some(1)));
}
