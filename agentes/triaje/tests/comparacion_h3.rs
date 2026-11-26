mod banco;
use agente_triaje::{comparacion::medir, Estimacion};
use lima_contratos::IncidenteId;
#[test]
fn mejora_media_simple_en_ocho_de_diez_sin_descartar_incidentes() {
    let mut victorias = 0;
    for semilla in 1..=10 {
        let (fifo, e6) = banco::comparar(semilla);
        println!(
            "SEED={semilla} FIFO={} E6={} FIFO_PONDERADA={} E6_PONDERADA={}",
            fifo.respuesta_media, e6.respuesta_media, fifo.respuesta_ponderada, e6.respuesta_ponderada
        );
        assert_eq!(fifo.atenciones.len(), 40);
        assert_eq!(e6.atenciones.len(), 40);
        assert_eq!(fifo.atenciones.last().unwrap().fin, e6.atenciones.last().unwrap().fin);
        if e6.respuesta_media + 1e-9 < fifo.respuesta_media {
            victorias += 1;
        }
    }
    println!("VICTORIAS_MEDIA_SIMPLE={victorias}/10");
    assert!(victorias >= 8);
}
#[test]
fn la_media_no_mejora_si_se_eliminan_los_trabajos_lentos() {
    let c = vec![
        Estimacion { id: IncidenteId::nuevo("a"), costo: 1, valor: 1 },
        Estimacion { id: IncidenteId::nuevo("b"), costo: 100, valor: 1 },
    ];
    assert!(medir(&[c[0].id.clone()], &c).is_err());
    assert!(medir(&[c[0].id.clone(), c[0].id.clone()], &c).is_err());
    let m = medir(&[c[0].id.clone(), c[1].id.clone()], &c).unwrap();
    assert_eq!(m.respuesta_media, 51.0);
    assert_eq!(m.espera_media, 0.5);
}
