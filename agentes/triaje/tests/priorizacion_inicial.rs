//! Pruebas de integración del E6, Hito 1: contratos y doctrina oficiales.
use agente_triaje::Triaje;
use lima_contratos::{
    Agente, Contexto, Doctrina, Evento, Incidente, IncidenteId, MapaDeLima, Mensaje, NodoId, Tipo,
    Triaje as NivelTriaje, UnidadId,
};
use lima_simulador::Simulador;

fn datos() -> (Doctrina, MapaDeLima) {
    let doctrina = Doctrina::desde_json(include_str!("../../../datos/doctrina.json"))
        .expect("doctrina válida");
    let mapa = MapaDeLima::desde_json(include_str!("../../../datos/mapa_ejemplo.json"))
        .expect("mapa válido");
    (doctrina, mapa)
}

fn reporte(id: &str, tipo: Tipo, gravedad: u8, triaje: Option<NivelTriaje>, t: f64) -> Mensaje {
    Mensaje {
        t,
        origen: "prueba".into(),
        evento: Evento::IncidenteReportado {
            incidente: Incidente {
                id: IncidenteId::nuevo(id),
                tipo,
                nodo: NodoId(1),
                distrito: "Surco".into(),
                gravedad,
                nivel_emergencia: 1,
                codigo_incendio: None,
                triaje,
                heridos: 0,
                demanda: Default::default(),
            },
        },
    }
}

fn procesar(
    agente: &mut Triaje,
    mensaje: &Mensaje,
    doctrina: &Doctrina,
    mapa: &MapaDeLima,
) -> Vec<Evento> {
    let ctx = Contexto {
        ahora_s: mensaje.t,
        mapa,
        doctrina,
    };
    agente.manejar(mensaje, &ctx)
}

#[test]
fn triaje_medico_usa_el_mapeo_de_doctrina_v2() {
    let (doctrina, mapa) = datos();
    for (nivel, esperado) in [
        (NivelTriaje::I, 5),
        (NivelTriaje::II, 4),
        (NivelTriaje::III, 3),
        (NivelTriaje::IV, 2),
    ] {
        let mut agente = Triaje::default();
        let mensaje = reporte("INC-M", Tipo::Medico, 3, Some(nivel), 10.0);
        let salidas = procesar(&mut agente, &mensaje, &doctrina, &mapa);
        assert_eq!(
            salidas,
            vec![Evento::PrioridadIncidente {
                id: IncidenteId::nuevo("INC-M"),
                prioridad_base: esperado,
                prioridad: f32::from(esperado) / 5.0,
                orden: 1,
            }]
        );
    }
}

#[test]
fn publica_orden_completo_por_prioridad_y_antiguedad() {
    let (doctrina, mapa) = datos();
    let mut agente = Triaje::default();
    let entradas = [
        reporte("INC-BAJO", Tipo::Medico, 2, Some(NivelTriaje::IV), 10.0),
        reporte("INC-MEDIO", Tipo::Robo, 3, None, 11.0),
        reporte("INC-ALTO", Tipo::Medico, 5, Some(NivelTriaje::I), 12.0),
    ];
    for entrada in &entradas[..2] {
        procesar(&mut agente, entrada, &doctrina, &mapa);
    }
    let salidas = procesar(&mut agente, &entradas[2], &doctrina, &mapa);
    let orden: Vec<_> = salidas
        .iter()
        .filter_map(|evento| {
            let Evento::PrioridadIncidente { id, orden, .. } = evento else {
                return None;
            };
            Some((id.0.as_str(), *orden))
        })
        .collect();
    assert_eq!(
        orden,
        vec![("INC-ALTO", 1), ("INC-MEDIO", 2), ("INC-BAJO", 3)]
    );
}

#[test]
fn empate_de_llegada_y_gravedad_se_resuelve_por_id() {
    let (doctrina, mapa) = datos();
    let mut a = Triaje::default();
    let mut b = Triaje::default();
    let inc_a = reporte("INC-A", Tipo::Robo, 3, None, 10.0);
    let inc_b = reporte("INC-B", Tipo::Robo, 3, None, 10.0);
    procesar(&mut a, &inc_b, &doctrina, &mapa);
    let orden_a = procesar(&mut a, &inc_a, &doctrina, &mapa);
    procesar(&mut b, &inc_a, &doctrina, &mapa);
    let orden_b = procesar(&mut b, &inc_b, &doctrina, &mapa);
    assert_eq!(orden_a, orden_b);
    assert!(matches!(
        &orden_a[0],
        Evento::PrioridadIncidente { id, orden: 1, .. } if id.0 == "INC-A"
    ));
}

#[test]
fn reporte_duplicado_no_duplica_incidentes() {
    let (doctrina, mapa) = datos();
    let mut agente = Triaje::default();
    let mensaje = reporte("INC-1", Tipo::Incendio, 5, None, 10.0);
    assert_eq!(procesar(&mut agente, &mensaje, &doctrina, &mapa).len(), 1);
    assert!(procesar(&mut agente, &mensaje, &doctrina, &mapa).is_empty());
}

#[test]
fn unidad_en_se_acepta_sin_publicar_prioridades_espurias() {
    let (doctrina, mapa) = datos();
    let mut agente = Triaje::default();
    let mensaje = Mensaje {
        t: 20.0,
        origen: "ambulancia".into(),
        evento: Evento::UnidadEn {
            unidad: UnidadId::nuevo("AMB-01"),
            nodo: NodoId(1),
            restante_m: 10.0,
        },
    };
    assert!(agente.escucha(&mensaje.evento));
    assert!(procesar(&mut agente, &mensaje, &doctrina, &mapa).is_empty());
}

#[test]
fn simulador_adjunta_instante_y_origen_al_evento_publicado() {
    let (doctrina, mapa) = datos();
    let mut simulador = Simulador::nuevo(&mapa, &doctrina, 5.0, 30.0);
    simulador.registrar(Box::new(Triaje::default()));
    simulador.inyectar(reporte("INC-17", Tipo::Robo, 3, None, 12.0));
    let registro = simulador.ejecutar().expect("simulación determinista");
    let publicado = registro
        .iter()
        .find(|mensaje| matches!(mensaje.evento, Evento::PrioridadIncidente { .. }))
        .expect("el agente debe emitir PrioridadIncidente");
    assert_eq!(publicado.t, 12.0);
    assert_eq!(publicado.origen, "triaje");
}
