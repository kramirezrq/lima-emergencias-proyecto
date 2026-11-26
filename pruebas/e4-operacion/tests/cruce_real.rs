mod comun;
use agente_consenso::{Consenso, FallaDeRed, FallaProgramada};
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
fn orden(t: f64) -> Mensaje {
    mensaje(
        t,
        Evento::UnidadAsignada {
            unidad: UnidadId::nuevo("SER-A"),
            incidente: IncidenteId::nuevo("I-1"),
            plan_id: Some(PlanId(1)),
            destino: None,
            tipo_ambulancia: None,
        },
    )
}
fn ejecutar(nivel: u8, consenso: bool, particion: bool, aprobar: bool) -> Vec<Mensaje> {
    let (mapa, doctrina) = (mapa(), doctrina());
    let mut sim = Simulador::nuevo(&mapa, &doctrina, 1.0, 30.0);
    sim.registrar(Box::new(patrulla()));
    if consenso {
        let mut c = Consenso::nuevo(5, 42).con_flota(vec![unidad("SER-A", 0)]);
        if particion {
            c = c.con_fallas(vec![FallaProgramada {
                t_s: 0.0,
                falla: FallaDeRed::Particion(vec![vec![0], vec![1], vec![2], vec![3], vec![4]]),
            }]);
        }
        sim.registrar(Box::new(c));
    }
    sim.inyectar(mensaje(
        1.0,
        Evento::IncidenteReportado { incidente: incidente("I-1", 4, "San Borja", nivel) },
    ));
    if aprobar {
        sim.inyectar(orden(3.0));
    }
    sim.ejecutar().unwrap()
}
fn movio(log: &[Mensaje]) -> bool {
    log.iter().any(|m| matches!(m.evento, Evento::UnidadEn { .. }))
}
#[test]
fn urgencia_cruza_solo_despues_del_acuerdo_real_y_de_la_orden_aprobada() {
    let log = ejecutar(2, true, false, true);
    for m in &log {
        println!("{}", serde_json::to_string(m).unwrap());
    }
    let solicitud = log
        .iter()
        .position(|m| {
            m.origen == "serenazgo" && matches!(m.evento, Evento::SolicitudCruce { urgencia: true, .. })
        })
        .unwrap();
    let acuerdo = log
        .iter()
        .position(|m| {
            m.origen == "consenso" && matches!(m.evento, Evento::CruceAcordado { termino: 1.., .. })
        })
        .unwrap();
    let gps = log.iter().position(|m| matches!(m.evento, Evento::UnidadEn { .. })).unwrap();
    assert!(solicitud < acuerdo && acuerdo < gps);
    assert!(log[gps].t >= 3.0);
    assert!(log
        .iter()
        .any(|m| matches!(m.evento, Evento::UnidadEn { nodo: NodoId(4), restante_m: 0.0, .. })));
    assert_eq!(log.iter().filter(|m| matches!(m.evento, Evento::SolicitudCruce { .. })).count(), 1);
    assert_eq!(log.iter().filter(|m| matches!(m.evento, Evento::NotificarPNP { .. })).count(), 1);
}
#[test]
fn acuerdo_no_sustituye_la_aprobacion_de_despacho() {
    let log = ejecutar(2, true, false, false);
    assert!(log.iter().any(|m| matches!(m.evento, Evento::CruceAcordado { .. })));
    assert!(!movio(&log));
}
#[test]
fn sin_urgencia_no_se_pide_ni_cruza_aunque_llegue_una_orden() {
    let log = ejecutar(1, true, false, true);
    assert!(!log
        .iter()
        .any(|m| matches!(m.evento, Evento::SolicitudCruce { .. } | Evento::CruceAcordado { .. })));
    assert!(!movio(&log));
}
#[test]
fn sin_e7_o_sin_mayoria_no_se_cruza() {
    for (e7, particion) in [(false, false), (true, true)] {
        let log = ejecutar(2, e7, particion, true);
        assert!(log.iter().any(|m| matches!(m.evento, Evento::SolicitudCruce { .. })));
        assert!(!log.iter().any(|m| matches!(m.evento, Evento::CruceAcordado { .. })));
        assert!(!movio(&log));
    }
}
#[test]
fn provincia_distinta_se_rechaza_en_configuracion_sin_inferir_nombres() {
    let p = Serenazgo::con_flota(
        Territorio::nuevo("Surco", [NodoId(0), NodoId(1)]).unwrap(),
        vec![unidad("SER-A", 0)],
    );
    let v = Vecino::nuevo("Callao", Territorio::nuevo("La Perla", [NodoId(2)]).unwrap()).unwrap();
    assert!(p.con_vecinos("Lima", vec![v]).is_err());
}
