mod comun;
#[path = "comun/http.rs"]
mod http;
use agente_admision::{modelo::ExtractorHttp, Admision, CatalogoVias, Extractores};
use comun::*;
use lima_contratos::*;
#[test]
fn principal_http_rechazado_usa_otro_endpoint_y_el_resultado_llega_geolocalizado_al_bus() {
    let (base1, h1) = http::servidor("503 Service Unavailable", "cuerpo no publicable".into(), "");
    let contenido = json().replace("\"nodo\":2", "\"nodo\":null");
    let body = serde_json::json!({"choices":[{"message":{"content":contenido}}]}).to_string();
    let (base2, h2) = http::servidor("200 OK", body, "");
    let principal =
        ExtractorHttp::nuevo(&base1, "clave-principal-sintetica", "muse-spark-configurable").unwrap();
    let alternativa =
        ExtractorHttp::nuevo(&base2, "clave-alternativa-sintetica", "muse-glimmer-configurable").unwrap();
    let (m, d) = (mapa(), doctrina());
    let c = CatalogoVias::desde_mapa(&m).unwrap();
    let e = Extractores { principal: &principal, alternativa: &alternativa, catalogo: &c };
    let ctx = Contexto { mapa: &m, doctrina: &d, ahora_s: 0.0 };
    let mut a = Admision::default();
    esperar(a.recibir_texto_localizado(&llamada(), "llamada sintética", &e, &ctx)).unwrap();
    assert!(
        matches!(&a.al_tick(&ctx)[..],[Evento::IncidenteReportado{incidente}]if incidente.nodo==NodoId(2))
    );
    let r1 = h1.join().unwrap();
    let r2 = h2.join().unwrap();
    assert!(r1.contains("muse-spark-configurable"));
    assert!(r2.contains("muse-glimmer-configurable"));
    assert!(!r2.contains("clave-principal-sintetica"));
}
