mod datos_triaje;
use agente_triaje::{PriorizadorBase, Triaje};
use datos_triaje::{datos, reporte};
use lima_contratos::puertos::PriorizadorDeIncidentes;
use lima_contratos::{Agente, Contexto, Evento, Tipo};

#[test]
fn siete_tipos_usan_prioridad_base_de_doctrina() {
    let (doctrina, mapa) = datos();
    let ctx = Contexto {
        ahora_s: 0.0,
        doctrina: &doctrina,
        mapa: &mapa,
    };
    for (tipo, base) in [
        (Tipo::Incendio, 5),
        (Tipo::Accidente, 4),
        (Tipo::Medico, 3),
        (Tipo::FugaGas, 4),
        (Tipo::Rescate, 4),
        (Tipo::Robo, 3),
        (Tipo::Rina, 2),
    ] {
        let mut mensaje = reporte("A", 0.0, 3);
        let Evento::IncidenteReportado { incidente } = &mut mensaje.evento else {
            unreachable!()
        };
        incidente.tipo = tipo;
        let salidas = Triaje::default().manejar(&mensaje, &ctx);
        assert!(
            matches!(&salidas[0], Evento::PrioridadIncidente { prioridad_base, .. } if *prioridad_base == base)
        );
    }
}

#[test]
fn cambio_valido_de_doctrina_se_refleja_en_el_puerto() {
    let (mut doctrina, _) = datos();
    doctrina
        .incidentes
        .get_mut(&Tipo::Robo)
        .unwrap()
        .prioridad_base = Some(5);
    let Evento::IncidenteReportado { mut incidente } = reporte("A", 0.0, 3).evento else {
        unreachable!()
    };
    incidente.tipo = Tipo::Robo;
    assert_eq!(
        PriorizadorBase::nuevo(&doctrina).priorizar(&[incidente])[0].1,
        1.0
    );
}
