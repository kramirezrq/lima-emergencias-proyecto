mod comun;
use agente_admision::{CatalogoVias, DireccionConocida, ErrorAdmision};
use comun::*;
use lima_contratos::*;
fn direccion(via: &str, nodo: u32, distrito: &str) -> DireccionConocida {
    DireccionConocida { via: via.into(), nodo: NodoId(nodo), distrito: distrito.into() }
}
#[test]
fn resuelve_via_sin_nodo_y_no_acepta_el_nodo_inventado_por_el_modelo() {
    let m = mapa();
    let c = CatalogoVias::nuevo(&m, vec![direccion("Av. Primavera 20", 2, "Surco")]).unwrap();
    assert_eq!(c.resolver("  AV PRIMAVERA 20 ", "surco", None, &m), Ok(NodoId(2)));
    assert_eq!(c.resolver("Av. Primavera 20", "Surco", Some(NodoId(1)), &m), Err(ErrorAdmision::Ubicacion));
    assert_eq!(c.resolver("calle inventada", "Surco", Some(NodoId(2)), &m), Err(ErrorAdmision::Ubicacion));
    assert_eq!(c.resolver("Av. Primavera 20", "San Borja", None, &m), Err(ErrorAdmision::Ubicacion));
}
#[test]
fn homonimos_exigen_precision_aunque_el_modelo_escoja_un_nodo_existente() {
    let m = mapa();
    let c =
        CatalogoVias::nuevo(&m, vec![direccion("Primavera", 1, "Surco"), direccion("Primavera", 2, "Surco")])
            .unwrap();
    assert_eq!(c.resolver("Primavera", "Surco", Some(NodoId(2)), &m), Err(ErrorAdmision::UbicacionAmbigua));
}
#[test]
fn catalogo_y_mapa_deben_tener_nodos_validos_y_distritos_confirmados() {
    let mut m = mapa();
    assert!(CatalogoVias::nuevo(&m, vec![direccion("calle", 999, "Surco")]).is_err());
    assert!(CatalogoVias::nuevo(&m, vec![direccion("calle", 2, "distrito inventado")]).is_err());
    let c = CatalogoVias::nuevo(&m, vec![direccion("calle", 2, "Surco")]).unwrap();
    m.nodos.retain(|n| n.id != NodoId(2));
    assert!(c.resolver("calle", "Surco", None, &m).is_err());
}
#[test]
fn desde_mapa_usa_solo_nombres_con_etiqueta_y_no_adivina_vias_de_surco() {
    let m = mapa();
    let c = CatalogoVias::desde_mapa(&m).unwrap();
    let n = m.nodos.iter().find(|n| n.id == NodoId(2)).unwrap();
    assert_eq!(c.resolver(&n.nombre, "Surco", None, &m), Ok(NodoId(2)));
    let mut sin_nombres = m;
    for n in &mut sin_nombres.nodos {
        n.nombre.clear();
    }
    let c = CatalogoVias::desde_mapa(&sin_nombres).unwrap();
    assert!(c.resolver("Av Primavera 20", "Surco", Some(NodoId(2)), &sin_nombres).is_err());
}
