use lima_aguila_nucleo::{capas_del_mapa, comparar_orden, llegadas_de, metricas_de, validar_mapa, Catalogo, Datos};
use lima_contratos::{Incidente, IncidenteId, NodoId, Tipo};
use lima_simulador::Llegada;

fn incidente(id: &str, gravedad: u8) -> Incidente {
    Incidente {
        id: IncidenteId::nuevo(id), tipo: Tipo::Medico, nodo: NodoId(0), distrito: "Surco".into(),
        gravedad, nivel_emergencia: 1, codigo_incendio: None, triaje: None, heridos: 0, demanda: Default::default(),
    }
}

/// El ejemplo a mano del Hito 0 (`simulador/tests/metricas.rs`).
fn llegadas_hito_0() -> Vec<Llegada> {
    [(0.0, "INC-1", 1), (10.0, "INC-2", 1), (20.0, "INC-3", 5)]
        .iter()
        .map(|&(t, id, g)| Llegada { t, incidente: incidente(id, g) })
        .collect()
}

#[test]
fn comparar_orden_reproduce_los_valores_a_mano_del_hito_0() {
    let c = comparar_orden(&llegadas_hito_0(), 1, 100.0).unwrap();
    assert_eq!(format!("{:.1}", c.por_gravedad.espera_ponderada_s), "84.3");
    assert_eq!(format!("{:.1}", c.fifo.espera_ponderada_s), "141.4");
    assert_eq!(c.fifo.espera_media_s, 90.0);
    assert_eq!(c.por_gravedad.atenciones[1].incidente, "INC-3");
}

#[test]
fn comparar_orden_rechaza_entradas_sin_sentido() {
    assert!(comparar_orden(&llegadas_hito_0(), 0, 100.0).is_err());
    assert!(comparar_orden(&llegadas_hito_0(), 1, 0.0).is_err());
    assert!(comparar_orden(&[], 1, 100.0).is_err());
}

#[test]
fn las_llegadas_salen_de_cualquier_escenario_aunque_no_sea_ejecutable() {
    let catalogo = Catalogo::incluido().unwrap();
    let llegadas = llegadas_de(catalogo.buscar("cola_mayor_que_flota").unwrap());
    assert_eq!(llegadas.len(), 12);
    let c = comparar_orden(&llegadas, 2, 300.0).unwrap();
    assert!(c.por_gravedad.espera_ponderada_s <= c.fifo.espera_ponderada_s);
}

#[test]
fn sin_unidades_asignadas_no_hay_media_de_respuesta() {
    let (catalogo, datos) = (Catalogo::incluido().unwrap(), Datos::incluidos().unwrap());
    let registro = lima_aguila_nucleo::correr(catalogo.buscar("incendio_con_heridos").unwrap(), &datos).unwrap();
    let m = metricas_de(&registro);
    assert_eq!((m.media_s, m.incidentes_reportados), (None, 1));
}

#[test]
fn el_geojson_de_surco_tiene_todas_las_calles_zonas_y_clinicas() {
    let datos = Datos::incluidos().unwrap();
    let capas = capas_del_mapa(&datos.mapa_surco);
    let cuenta = |v: &serde_json::Value| v["features"].as_array().unwrap().len();
    assert_eq!((cuenta(&capas.calles), cuenta(&capas.zonas), cuenta(&capas.clinicas)), (6619, 6, 4));
    let primera = &capas.calles["features"][0];
    assert_eq!(primera["geometry"]["type"], "LineString");
    let [oeste, sur, este, norte] = capas.limites;
    assert!(oeste < este && sur < norte && (-77.1..-76.8).contains(&oeste) && (-12.2..-12.0).contains(&sur));
    assert!(capas.atribucion.contains("OpenStreetMap"));
}

#[test]
fn el_mapa_de_surco_es_valido_y_conecta_zonas_con_clinicas() {
    let v = validar_mapa(&Datos::incluidos().unwrap().mapa_surco);
    assert!(v.valido, "{:?}", v.error);
    assert_eq!((v.nodos, v.aristas, v.rutas.len()), (4819, 6619, 24));
    assert!(v.rutas.iter().all(|r| r.costo_s.is_some_and(|c| c < 3600.0)));
}
