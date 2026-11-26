mod comun;
use agente_despachador::Despachador;
use comun::*;
use lima_contratos::*;
use lima_simulador::{verificar, ComandanteSimulado, Escenario, Simulador};
#[test]
fn escenario_dorado_real_de_rechazo_y_repropuesta() {
    let m = Mundo::nuevo();
    let e: Escenario = serde_json::from_str(include_str!(
        "../../../escenarios/plan_rechazado_repropone.json"
    ))
    .unwrap();
    let mut sim = Simulador::nuevo(&m.mapa, &m.doctrina, e.tick_s, e.duracion_s);
    sim.registrar(Box::new(Despachador::nuevo(e.unidades).unwrap()));
    for entrada in e.entradas {
        sim.inyectar(entrada);
    }
    let registro = sim.ejecutar().unwrap();
    assert!(
        verificar(&registro, &e.esperados).is_ok(),
        "{:?}",
        verificar(&registro, &e.esperados)
    );
}
#[test]
fn simulador_y_comandante_con_dos_incidentes_no_reasignan_la_misma_unidad() {
    let m = Mundo::nuevo();
    let mut sim = Simulador::nuevo(&m.mapa, &m.doctrina, 1.0, 20.0);
    sim.registrar(Box::new(
        Despachador::nuevo(flota(TipoUnidad::Bomberos, 3)).unwrap(),
    ));
    sim.registrar(Box::new(ComandanteSimulado));
    for (t, id) in [(1.0, "I1"), (2.0, "I2")] {
        sim.inyectar(Mensaje {
            t,
            origen: "entrada".into(),
            evento: entrada(incidente(id, Tipo::Incendio)),
        });
    }
    let log = sim.ejecutar().unwrap();
    let mut usadas = std::collections::BTreeSet::new();
    for msg in &log {
        if let Evento::UnidadAsignada {
            unidad, plan_id, ..
        } = &msg.evento
        {
            assert!(usadas.insert(unidad.clone()));
            assert!(log.iter().any(
                |m| matches!(m.evento,Evento::PlanAprobado{plan_id:id}if Some(id)==*plan_id)
                    && m.t <= msg.t
            ));
        }
    }
    assert_eq!(usadas.len(), 3);
}
