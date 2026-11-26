mod comun;
#[path = "comun/http.rs"]
mod http;
use agente_admision::modelo::ExtractorHttp;
use comun::*;
use lima_contratos::puertos::ExtractorDeIncidente;

#[test]
fn transporte_opcional_envia_datos_y_clave_en_cabecera_y_valida_json_tipado() {
    let cuerpo = serde_json::json!({"choices":[{"message":{"content":json()}}]}).to_string();
    let (base, hijo) = http::servidor("200 OK", cuerpo, "");
    let servicio = ExtractorHttp::nuevo(&base, "clave-sintetica", "modelo-prueba").unwrap();
    assert_eq!(esperar(servicio.extraer("Hay un incendio")).unwrap(), borrador());
    let pedido = hijo.join().unwrap();
    assert!(pedido.starts_with("POST /v1/chat/completions "));
    let (cabeceras, cuerpo) = pedido.split_once("\r\n\r\n").unwrap();
    assert!(cabeceras.to_lowercase().contains("authorization: bearer clave-sintetica"));
    let datos: serde_json::Value = serde_json::from_str(cuerpo).unwrap();
    assert_eq!(datos["messages"][1]["content"], "Hay un incendio");
    assert_eq!(datos["stream"], false);
    assert!(datos.get("response_format").is_none());
    assert!(!cuerpo.contains("clave-sintetica"));
}

#[test]
fn error_http_inesperado_redireccion_o_cuerpo_invalido_no_devuelven_borrador_ni_filtran_cuerpo() {
    for (estado, cuerpo, cabecera) in [
        ("401 Unauthorized", "dato-no-publicable", ""),
        ("200 OK", "no json", ""),
        ("302 Found", "", "Location: https://example.invalid/\r\n"),
        ("200 OK", "{}", ""),
    ] {
        let (base, hijo) = http::servidor(estado, cuerpo.into(), cabecera);
        let servicio = ExtractorHttp::nuevo(&base, "clave-sintetica", "modelo-prueba").unwrap();
        let error = esperar(servicio.extraer("texto")).unwrap_err().to_string();
        assert!(!error.contains("clave-sintetica"));
        assert!(!error.contains("dato-no-publicable"));
        hijo.join().unwrap();
    }
}

#[test]
fn tamano_respuesta_excesivo_se_rechaza_y_la_configuracion_insegura_no_conecta() {
    let (base, hijo) = http::servidor("200 OK", "x".repeat(16385), "");
    assert!(esperar(
        ExtractorHttp::nuevo(&base, "clave-sintetica", "modelo-prueba").unwrap().extraer("texto")
    )
    .is_err());
    hijo.join().unwrap();
    for base in [
        "http://example.invalid/v1",
        "https://usuario:clave@example.invalid/v1",
        "https://example.invalid/v1?key=x",
        "file:///tmp/modelo",
    ] {
        assert!(ExtractorHttp::nuevo(base, "clave-sintetica", "modelo-prueba").is_err());
    }
}
