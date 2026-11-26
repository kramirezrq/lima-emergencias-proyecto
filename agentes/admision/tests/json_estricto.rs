mod comun;
use agente_admision::extraccion::extraer_borrador;
#[test]
fn campos_ajenos_no_se_ignoran_ni_pueden_decidir_despacho_o_distrito() {
    for campo in ["id", "distrito", "demanda", "orden", "codigo_incendio"] {
        let mut v: serde_json::Value = serde_json::from_str(&comun::json()).unwrap();
        v[campo] = serde_json::json!("dato no confiable");
        assert!(extraer_borrador(&v.to_string()).is_err());
    }
}
#[test]
fn json_excesivo_campos_invalidos_y_prefijos_no_llegan_a_borrador() {
    for s in [
        "x".repeat(16385),
        format!("```json\n{}\n```", comun::json()),
        comun::json().replace("\"heridos\":2", "\"heridos\":-1"),
        comun::json().replace("\"gravedad\":4", "\"gravedad\":NaN"),
    ] {
        assert!(extraer_borrador(&s).is_err());
    }
    assert!(extraer_borrador(&comun::json()).is_ok());
}
