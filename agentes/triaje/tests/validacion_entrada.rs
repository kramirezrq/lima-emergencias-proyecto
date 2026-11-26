mod datos_triaje;
use agente_triaje::{PriorizadorBase, Triaje};
use datos_triaje::{datos, reporte};
use lima_contratos::puertos::PriorizadorDeIncidentes;
use lima_contratos::{Agente, Contexto, Evento, Tipo};

#[test]
fn instante_invalido_no_ocupa_el_id_del_incidente() {
    let (doctrina, mapa) = datos();
    let ctx = Contexto {
        ahora_s: 0.0,
        doctrina: &doctrina,
        mapa: &mapa,
    };
    for t in [-1.0, f64::NAN, f64::INFINITY, f64::NEG_INFINITY] {
        let mut agente = Triaje::default();
        assert!(agente.manejar(&reporte("A", t, 3), &ctx).is_empty());
        assert_eq!(agente.manejar(&reporte("A", 0.0, 3), &ctx).len(), 1);
    }
}

#[test]
fn nivel_fuera_de_doctrina_se_rechaza_sin_modificar_la_cola() {
    let (doctrina, mapa) = datos();
    let ctx = Contexto {
        ahora_s: 0.0,
        doctrina: &doctrina,
        mapa: &mapa,
    };
    for nivel in [0, 4, 255] {
        let mut agente = Triaje::default();
        let mut entrada = reporte("A", 0.0, 3);
        let Evento::IncidenteReportado { incidente } = &mut entrada.evento else {
            unreachable!()
        };
        incidente.nivel_emergencia = nivel;
        assert!(agente.manejar(&entrada, &ctx).is_empty());
        assert_eq!(agente.manejar(&reporte("A", 0.0, 3), &ctx).len(), 1);
    }
}

#[test]
fn puerto_directo_no_emite_puntuaciones_fuera_de_rango() {
    let (mut doctrina, _) = datos();
    doctrina
        .incidentes
        .get_mut(&Tipo::Robo)
        .unwrap()
        .prioridad_base = Some(6);
    let Evento::IncidenteReportado { mut incidente } = reporte("A", 0.0, 3).evento else {
        unreachable!()
    };
    incidente.tipo = Tipo::Robo;
    assert!(PriorizadorBase::nuevo(&doctrina)
        .priorizar(&[incidente])
        .is_empty());
}

#[test]
fn nivel_valido_usa_el_tope_de_la_doctrina() {
    let (mut doctrina, mapa) = datos();
    doctrina.reglas.nivel_emergencia_max_simulado = 2;
    let ctx = Contexto {
        ahora_s: 0.0,
        doctrina: &doctrina,
        mapa: &mapa,
    };
    for nivel in [1, 2, 3] {
        let mut entrada = reporte("A", 0.0, 3);
        let Evento::IncidenteReportado { incidente } = &mut entrada.evento else {
            unreachable!()
        };
        incidente.nivel_emergencia = nivel;
        let salidas = Triaje::default().manejar(&entrada, &ctx);
        assert_eq!(salidas.len(), usize::from(nivel <= 2));
    }
}
