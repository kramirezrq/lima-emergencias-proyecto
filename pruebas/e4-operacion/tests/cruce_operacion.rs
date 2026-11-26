mod comun;
use agente_consenso::Consenso;
use agente_serenazgo::{Serenazgo, Territorio, Vecino};
use comun::*;
use lima_contratos::*;
use lima_simulador::Simulador;
fn patrulla() -> Serenazgo {
    Serenazgo::con_flota(
        Territorio::nuevo("Surco", [NodoId(0), NodoId(1)]).unwrap(),
        vec![unidad("SER-A", 0)],
    )
    .con_vecinos(
        "Lima",
        vec![Vecino::nuevo(
            "Lima",
            Territorio::nuevo("San Borja", [NodoId(2), NodoId(3), NodoId(4)]).unwrap(),
        )
        .unwrap()],
    )
    .unwrap()
}
fn orden() -> Mensaje {
    mensaje(
        3.0,
        Evento::UnidadAsignada {
            unidad: UnidadId::nuevo("SER-A"),
            incidente: IncidenteId::nuevo("I-1"),
            plan_id: Some(PlanId(1)),
            destino: None,
            tipo_ambulancia: None,
        },
    )
}
fn ejecutar(robo: bool, cierre: bool) -> Vec<Mensaje> {
    let (mapa, doctrina) = (mapa(), doctrina());
    let mut sim = Simulador::nuevo(&mapa, &doctrina, 0.25, 15.0);
    sim.registrar(Box::new(patrulla()));
    sim.registrar(Box::new(Consenso::nuevo(5, 42).con_flota(vec![unidad("SER-A", 0)])));
    let mut i = incidente("I-1", 4, "San Borja", 2);
    if robo {
        i.tipo = Tipo::Robo;
        i.gravedad = 4;
    }
    sim.inyectar(mensaje(1.0, Evento::IncidenteReportado { incidente: i }));
    sim.inyectar(orden());
    if cierre {
        sim.inyectar(mensaje(
            3.5,
            Evento::CalleCerrada {
                arista: AristaId(1),
                motivo: "barrera".into(),
                emisor: Emisor::Mml,
                latencia_s: 0.0,
                confiabilidad: 1.0,
            },
        ));
        sim.inyectar(mensaje(8.0, Evento::CalleReabierta { arista: AristaId(1) }));
    }
    sim.ejecutar().unwrap()
}
#[test]
fn una_orden_para_robo_urgente_tambien_necesita_acuerdo_real() {
    let log = ejecutar(true, false);
    let acuerdo = log
        .iter()
        .position(|m| m.origen == "consenso" && matches!(m.evento, Evento::CruceAcordado { .. }))
        .unwrap();
    let gps = log.iter().position(|m| matches!(m.evento, Evento::UnidadEn { .. })).unwrap();
    assert!(acuerdo < gps);
    assert!(log
        .iter()
        .any(|m| matches!(m.evento, Evento::UnidadEn { nodo: NodoId(4), restante_m: 0.0, .. })));
    assert!(
        !log.iter().any(|m| matches!(m.evento, Evento::NotificarPNP { .. })),
        "no inventa notificación de riña"
    );
}
#[test]
fn el_acuerdo_no_permite_atravesar_una_calle_cerrada_y_reapertura_reanuda() {
    let log = ejecutar(false, true);
    assert!(log
        .iter()
        .filter(|m| m.t >= 3.5 && m.t < 8.0)
        .all(|m| !matches!(m.evento, Evento::UnidadEn { nodo: NodoId(2..), .. })));
    assert!(!log.iter().any(|m| m.t < 8.0 && matches!(m.evento, Evento::UnidadEn { nodo: NodoId(4), .. })));
    assert!(
        log.iter()
            .any(|m| m.t >= 8.0
                && matches!(m.evento, Evento::UnidadEn { nodo: NodoId(4), restante_m: 0.0, .. }))
    );
}
