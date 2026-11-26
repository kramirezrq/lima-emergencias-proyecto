//! Verificacion del puerto PriorizadorDeIncidentes y su uso por el simulador.
use agente_triaje::PriorizadorBase;
use lima_contratos::puertos::PriorizadorDeIncidentes;
use lima_contratos::{Doctrina, Incidente, IncidenteId, NodoId, Tipo, Triaje};
use lima_simulador::{atender, Llegada};

fn doctrina() -> Doctrina {
    Doctrina::desde_json(include_str!("../../../datos/doctrina.json")).expect("doctrina v2 valida")
}

fn incidente(id: &str, tipo: Tipo, gravedad: u8, triaje: Option<Triaje>) -> Incidente {
    Incidente {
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
    }
}

#[test]
fn puerto_oficial_ordena_segun_prioridad_base_de_doctrina() {
    let doctrina = doctrina();
    let priorizador = PriorizadorBase::nuevo(&doctrina);
    let cola = vec![
        incidente("IV", Tipo::Medico, 3, Some(Triaje::IV)),
        incidente("II", Tipo::Medico, 3, Some(Triaje::II)),
        incidente("I", Tipo::Medico, 3, Some(Triaje::I)),
        incidente("III", Tipo::Medico, 3, Some(Triaje::III)),
    ];

    let prioridades = priorizador.priorizar(&cola);
    let ids: Vec<_> = prioridades.iter().map(|(id, _)| id.0.as_str()).collect();
    assert_eq!(ids, vec!["I", "II", "III", "IV"]);
    let valores: Vec<_> = prioridades.iter().map(|(_, p)| *p).collect();
    assert_eq!(valores, vec![1.0, 0.8, 0.6, 0.4]);
}

#[test]
fn empate_mantiene_orden_de_entrada_sin_mutar_la_cola() {
    let doctrina = doctrina();
    let priorizador = PriorizadorBase::nuevo(&doctrina);
    let cola = vec![
        incidente("INC-ANTIGUO", Tipo::Robo, 3, None),
        incidente("INC-RECIENTE", Tipo::Robo, 5, None),
    ];
    let copia = cola.clone();
    let ids: Vec<_> = priorizador
        .priorizar(&cola)
        .into_iter()
        .map(|(id, _)| id.0)
        .collect();

    assert_eq!(ids, vec!["INC-ANTIGUO", "INC-RECIENTE"]);
    assert_eq!(cola, copia);
}

#[test]
fn cola_vacia_produce_salida_vacia() {
    let doctrina = doctrina();
    let priorizador = PriorizadorBase::nuevo(&doctrina);
    assert!(priorizador.priorizar(&[]).is_empty());
}

#[test]
fn medico_sin_triaje_usa_gravedad_segun_contrato_del_nucleo() {
    let doctrina = doctrina();
    let priorizador = PriorizadorBase::nuevo(&doctrina);
    let cola = [incidente("SIN-NIVEL", Tipo::Medico, 4, None)];
    assert_eq!(priorizador.priorizar(&cola)[0].1, 0.8);
}

#[test]
fn simulador_puede_recibir_el_puerto_sin_conocer_al_agente() {
    let doctrina = doctrina();
    let priorizador = PriorizadorBase::nuevo(&doctrina);
    let llegadas = vec![
        Llegada {
            t: 0.0,
            incidente: incidente("LEVE-1", Tipo::Medico, 2, Some(Triaje::IV)),
        },
        Llegada {
            t: 10.0,
            incidente: incidente("LEVE-2", Tipo::Medico, 2, Some(Triaje::IV)),
        },
        Llegada {
            t: 20.0,
            incidente: incidente("CRITICO", Tipo::Medico, 5, Some(Triaje::I)),
        },
    ];
    let atenciones = atender(&llegadas, 1, 100.0, &priorizador);
    let ids: Vec<_> = atenciones.iter().map(|a| a.incidente.0.as_str()).collect();
    assert_eq!(ids, vec!["LEVE-1", "CRITICO", "LEVE-2"]);
}
