//! Comparación heterogénea declarada, con el agente real y todo el lote atendido.
#[path = "../tests/banco/mod.rs"]
mod banco;
fn main() {
    println!("semilla,n,recurso,fifo_espera,e6_espera,fifo_respuesta,e6_respuesta,fifo_ponderada,e6_ponderada,gana_simple");
    let mut victorias = 0;
    for semilla in 1..=10 {
        let (fifo, e6) = banco::comparar(semilla);
        let gana = e6.respuesta_media + 1e-9 < fifo.respuesta_media;
        victorias += usize::from(gana);
        println!(
            "{semilla},40,1,{},{},{},{},{},{},{gana}",
            fifo.espera_media,
            e6.espera_media,
            fifo.respuesta_media,
            e6.respuesta_media,
            fifo.respuesta_ponderada,
            e6.respuesta_ponderada
        );
    }
    println!("VICTORIAS_MEDIA_SIMPLE={victorias}/10; modelo heterogéneo estimado, no servidor uniforme ni rutas reales");
    assert!(victorias >= 8);
}
