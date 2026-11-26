use lima_contratos::{Evento, Incidente, IncidenteId, Mensaje, NodoId, Tipo, UnidadId};
use lima_falsos::{PriorizadorFifo, PriorizadorPorGravedad};
use lima_simulador::{atender, resumir, tiempo_medio_s, tiempos_de_respuesta, Llegada};

fn incidente(id: &str, gravedad: u8) -> Incidente {
    Incidente {
        id: IncidenteId::nuevo(id), tipo: Tipo::Medico, nodo: NodoId(0), distrito: "Surco".into(),
        gravedad, nivel_emergencia: 1, codigo_incendio: None, triaje: None, heridos: 0, demanda: Default::default(),
    }
}

fn reporte(t: f64, id: &str) -> Mensaje {
    Mensaje { t, origen: "admision".into(), evento: Evento::IncidenteReportado { incidente: incidente(id, 3) } }
}

fn asignada(t: f64, id: &str, unidad: &str) -> Mensaje {
    let evento = Evento::UnidadAsignada {
        unidad: UnidadId::nuevo(unidad), incidente: IncidenteId::nuevo(id),
        plan_id: None, destino: None, tipo_ambulancia: None,
    };
    Mensaje { t, origen: "despachador".into(), evento }
}

/// Un incidente leve que llega primero y uno grave que llega después, con una sola unidad.
fn llegadas() -> Vec<Llegada> {
    [(0.0, "INC-1", 1), (10.0, "INC-2", 1), (20.0, "INC-3", 5)]
        .iter()
        .map(|&(t, id, g)| Llegada { t, incidente: incidente(id, g) })
        .collect()
}

#[test]
fn el_tiempo_de_respuesta_cuenta_hasta_la_primera_unidad() {
    let registro = vec![reporte(10.0, "INC-1"), reporte(20.0, "INC-2"), asignada(40.0, "INC-1", "AMB-01"),
                        asignada(50.0, "INC-1", "BOM-01"), asignada(35.0, "INC-9", "AMB-02")];
    let tiempos = tiempos_de_respuesta(&registro);
    assert_eq!(tiempos.len(), 1);
    assert_eq!(tiempos[&IncidenteId::nuevo("INC-1")], 30.0);
    assert_eq!(tiempo_medio_s(&registro), Some(30.0));
}

#[test]
fn sin_unidades_asignadas_no_hay_tiempo_medio() {
    assert_eq!(tiempo_medio_s(&[reporte(1.0, "INC-1")]), None);
}

#[test]
fn fifo_atiende_en_orden_de_llegada() {
    let atenciones = atender(&llegadas(), 1, 100.0, &PriorizadorFifo);
    let esperas: Vec<f64> = atenciones.iter().map(|a| a.espera_s).collect();
    assert_eq!(esperas, vec![0.0, 90.0, 180.0]);
    let resumen = resumir(&atenciones).unwrap();
    assert_eq!(resumen.espera_media_s, 90.0);
    assert!((resumen.espera_ponderada_s - 990.0 / 7.0).abs() < 1e-9);
}

#[test]
fn por_gravedad_adelanta_al_grave_y_baja_la_espera_ponderada() {
    let atenciones = atender(&llegadas(), 1, 100.0, &PriorizadorPorGravedad);
    let orden: Vec<&str> = atenciones.iter().map(|a| a.incidente.0.as_str()).collect();
    assert_eq!(orden, vec!["INC-1", "INC-3", "INC-2"]);
    let resumen = resumir(&atenciones).unwrap();
    assert_eq!(resumen.espera_media_s, 90.0);
    assert!((resumen.espera_ponderada_s - 590.0 / 7.0).abs() < 1e-9);
}

#[test]
fn con_mas_unidades_nadie_espera() {
    let atenciones = atender(&llegadas(), 3, 100.0, &PriorizadorFifo);
    assert!(atenciones.iter().all(|a| a.espera_s == 0.0));
}

#[test]
fn sin_unidades_no_se_atiende_a_nadie() {
    assert!(atender(&llegadas(), 0, 100.0, &PriorizadorFifo).is_empty());
}
