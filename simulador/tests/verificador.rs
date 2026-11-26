use lima_contratos::{Evento, Mensaje, NodoId, UnidadId};
use lima_simulador::{verificar, Esperado};
use serde_json::json;

fn en(t: f64, unidad: &str, nodo: u32) -> Mensaje {
    Mensaje { t, origen: "x".into(), evento: Evento::UnidadEn { unidad: UnidadId::nuevo(unidad), nodo: NodoId(nodo), restante_m: 0.0 } }
}

fn esperado(valor: serde_json::Value) -> Vec<Esperado> {
    vec![serde_json::from_value(valor).unwrap()]
}

#[test]
fn por_defecto_basta_un_mensaje() {
    assert!(verificar(&[en(1.0, "AMB-01", 3)], &esperado(json!({"ev": "UnidadEn"}))).is_ok());
    assert!(verificar(&[], &esperado(json!({"ev": "UnidadEn"}))).is_err());
}

#[test]
fn veces_max_cero_exige_ausencia() {
    let registro = [en(1.0, "AMB-01", 3)];
    assert!(verificar(&registro, &esperado(json!({"ev": "UnidadAveriada", "veces_max": 0}))).is_ok());
    assert!(verificar(&registro, &esperado(json!({"ev": "UnidadEn", "veces_max": 0}))).is_err());
}

#[test]
fn cuenta_los_mensajes_hasta_el_limite() {
    let registro = [en(1.0, "AMB-01", 3), en(5.0, "AMB-01", 4), en(9.0, "AMB-01", 5)];
    assert!(verificar(&registro, &esperado(json!({"ev": "UnidadEn", "antes_de_s": 5.0, "veces_min": 2, "veces_max": 2}))).is_ok());
    assert!(verificar(&registro, &esperado(json!({"ev": "UnidadEn", "veces_min": 4}))).is_err());
}

#[test]
fn los_campos_deben_coincidir() {
    let registro = [en(1.0, "AMB-01", 3), en(2.0, "PAT-01", 7)];
    assert!(verificar(&registro, &esperado(json!({"ev": "UnidadEn", "campos": {"unidad": "PAT-01", "nodo": 7}}))).is_ok());
    assert!(verificar(&registro, &esperado(json!({"ev": "UnidadEn", "campos": {"unidad": "PAT-01", "nodo": 3}}))).is_err());
}
