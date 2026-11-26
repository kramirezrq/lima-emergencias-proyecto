mod datos_triaje;
use agente_triaje::PriorizadorBase;
use datos_triaje::{datos, reporte};
use lima_contratos::Evento;
use lima_falsos::PriorizadorFifo;
use lima_simulador::{atender, resumir, Llegada};

#[test]
fn servicio_uniforme_puede_mejorar_ponderada_sin_mejorar_media_simple() {
    let (doctrina, _) = datos();
    let entradas: Vec<_> = [("A", 0.0, 1), ("B", 1.0, 1), ("C", 2.0, 5)]
        .into_iter()
        .map(|(id, t, g)| {
            let Evento::IncidenteReportado { incidente } = reporte(id, t, g).evento else {
                unreachable!()
            };
            Llegada { t, incidente }
        })
        .collect();
    let fifo = resumir(&atender(&entradas, 1, 100.0, &PriorizadorFifo)).unwrap();
    let e6 = resumir(&atender(
        &entradas,
        1,
        100.0,
        &PriorizadorBase::nuevo(&doctrina),
    ))
    .unwrap();
    assert!((fifo.espera_media_s - 99.0).abs() < 1e-9);
    assert!((e6.espera_media_s - fifo.espera_media_s).abs() < 1e-9);
    assert!(e6.espera_ponderada_s < fifo.espera_ponderada_s);
}
