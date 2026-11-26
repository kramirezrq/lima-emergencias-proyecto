use agente_consenso::{Cluster, ConfigRaft};

#[test]
fn medir_recuperacion_en_1000_semillas() {
    let mut tiempos = Vec::new();

    for semilla in 0..1000_u64 {
        let mut cluster = Cluster::nuevo(5, semilla, ConfigRaft::default());

        // Esperar a que aparezca el primer líder.
        for _ in 0..1000 {
            if cluster.lider().is_some() {
                break;
            }
            cluster.paso();
        }

        let lider_inicial = cluster
            .lider()
            .unwrap_or_else(|| panic!("Sin líder inicial: semilla {semilla}"));

        // Provocar la caída del líder y registrar el tiempo.
        let tiempo_caida = cluster.reloj_ms;
        cluster.tumbar(lider_inicial);

        let mut recuperacion = None;

        // Esperar a que se elija otro líder.
        for _ in 0..1000 {
            cluster.paso();

            if let Some(nuevo_lider) = cluster.lider() {
                if nuevo_lider != lider_inicial {
                    recuperacion = Some(cluster.reloj_ms - tiempo_caida);
                    break;
                }
            }
        }

        let tiempo = recuperacion.unwrap_or_else(|| panic!("Sin recuperación: semilla {semilla}"));

        tiempos.push(tiempo);
    }

    tiempos.sort_unstable();

    let minimo = tiempos[0];
    let maximo = tiempos[tiempos.len() - 1];
    let suma: u64 = tiempos.iter().sum();
    let promedio = suma as f64 / tiempos.len() as f64;
    let mediana = tiempos[tiempos.len() / 2];
    let percentil_95 = tiempos[949];

    println!("\n=== MÉTRICAS DE RECUPERACIÓN RAFT ===");
    println!("Semillas analizadas: {}", tiempos.len());
    println!("Tiempo mínimo: {minimo} ms");
    println!("Tiempo máximo: {maximo} ms");
    println!("Tiempo promedio: {promedio:.2} ms");
    println!("Mediana aproximada: {mediana} ms");
    println!("Percentil 95: {percentil_95} ms");

    assert!(maximo < 2000, "Alguna recuperación tardó 2 segundos o más");
}
