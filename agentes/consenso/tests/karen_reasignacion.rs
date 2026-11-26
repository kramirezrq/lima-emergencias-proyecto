//! Pruebas de Karen (E7): sustitucion tras averia y aviso de deficit.
//! E5 se representa mediante una asignacion de prueba; no requiere su agente real.
use agente_consenso::Consenso;
use lima_contratos::{
    Agente, Contexto, Doctrina, Evento, IncidenteId, MapaDeLima, Mensaje, Unidad, UnidadId,
};

fn entorno() -> (MapaDeLima, Doctrina, Vec<Unidad>, Mensaje) {
    let mapa = MapaDeLima::desde_json(include_str!("../../../datos/mapa_ejemplo.json")).unwrap();
    let doctrina = Doctrina::desde_json(include_str!("../../../datos/doctrina.json")).unwrap();
    let escenario: serde_json::Value = serde_json::from_str(include_str!(
        "../../../escenarios/unidad_averiada_reasigna.json"
    ))
    .unwrap();
    let flota = serde_json::from_value(escenario["unidades"].clone()).unwrap();
    let incidente = serde_json::from_value(escenario["entradas"][0].clone()).unwrap();
    (mapa, doctrina, flota, incidente)
}

fn enviar(
    agente: &mut Consenso,
    mapa: &MapaDeLima,
    doctrina: &Doctrina,
    mensaje: Mensaje,
) -> Vec<Evento> {
    let ctx = Contexto {
        ahora_s: mensaje.t,
        mapa,
        doctrina,
    };
    agente.manejar(&mensaje, &ctx)
}

fn asignacion_inicial() -> Mensaje {
    Mensaje {
        t: 15.0,
        origen: "despachador-falso".into(),
        evento: Evento::UnidadAsignada {
            unidad: UnidadId::nuevo("AMB-01"),
            incidente: IncidenteId::nuevo("INC-901"),
            plan_id: None,
            destino: None,
            tipo_ambulancia: None,
        },
    }
}

fn averia() -> Mensaje {
    Mensaje {
        t: 60.0,
        origen: "simulador".into(),
        evento: Evento::UnidadAveriada {
            unidad: UnidadId::nuevo("AMB-01"),
            causa: "motor".into(),
        },
    }
}

#[test]
fn averia_con_reemplazo_selecciona_amb_02_por_tiempo() {
    let (mapa, doctrina, flota, incidente) = entorno();
    let mut agente = Consenso::nuevo(5, 42).con_flota(flota);
    enviar(&mut agente, &mapa, &doctrina, incidente);
    enviar(&mut agente, &mapa, &doctrina, asignacion_inicial());
    let salida = enviar(&mut agente, &mapa, &doctrina, averia());
    assert!(
        salida.iter().any(|evento| matches!(evento,
            Evento::UnidadAsignada { unidad, incidente, .. }
            if *unidad == UnidadId::nuevo("AMB-02") && *incidente == IncidenteId::nuevo("INC-901")
        )),
        "la averia confirmada debe asignar la ambulancia de menor tiempo de viaje"
    );
    assert!(
        !salida
            .iter()
            .any(|evento| matches!(evento, Evento::Deficit { .. })),
        "no debe haber deficit si hay reemplazo"
    );
}

#[test]
fn averia_sin_reemplazo_emite_deficit_una_sola_vez() {
    let (mapa, doctrina, mut flota, incidente) = entorno();
    flota.retain(|unidad| unidad.id == UnidadId::nuevo("AMB-01"));
    let mut agente = Consenso::nuevo(5, 42).con_flota(flota);
    enviar(&mut agente, &mapa, &doctrina, incidente);
    enviar(&mut agente, &mapa, &doctrina, asignacion_inicial());
    let salida = enviar(&mut agente, &mapa, &doctrina, averia());
    assert!(
        salida.iter().any(|evento| matches!(evento,
            Evento::Deficit { incidente, pedidas: 1, asignadas: 0, faltan: 1, .. }
            if *incidente == IncidenteId::nuevo("INC-901")
        )),
        "debe avisarse de una unidad faltante"
    );
    assert!(
        !salida
            .iter()
            .any(|evento| matches!(evento, Evento::UnidadAsignada { .. })),
        "sin reemplazo no puede publicarse una asignacion"
    );
    let repetido = enviar(&mut agente, &mapa, &doctrina, averia());
    assert!(
        !repetido
            .iter()
            .any(|evento| matches!(evento, Evento::Deficit { .. })),
        "no repetir deficit para la misma averia"
    );
}
