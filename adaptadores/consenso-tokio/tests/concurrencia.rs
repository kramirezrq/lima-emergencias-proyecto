//! Criterios del Hito 4 para E7: los mismos de Raft, ahora con réplicas concurrentes.
//! `start_paused` usa el reloj virtual de tokio: los segundos son simulados y reproducibles.
use agente_consenso::rpc::Azar;
use agente_consenso::{Cluster, Comando, ConfigRaft};
use lima_consenso_tokio::ClusterTokio;
use lima_contratos::PlanId;
use std::time::Duration;
use tokio::time::{sleep, Instant};

const REPLICAS: usize = 5;
const PLAZO: Duration = Duration::from_secs(3);

fn plan(n: u32) -> Comando {
    Comando::AprobarPlan { plan_id: PlanId(n) }
}

/// Solo los comandos del despacho, sin las entradas `Nada` de cada líder nuevo.
fn comandos(log: Vec<agente_consenso::Entrada>) -> Vec<Comando> {
    log.into_iter()
        .map(|e| e.comando)
        .filter(|c| *c != Comando::Nada)
        .collect()
}

fn un_lider_por_termino(cluster: &ClusterTokio) {
    for (termino, lideres) in cluster.lideres_por_termino() {
        assert!(
            lideres.len() <= 1,
            "término {termino} con líderes {lideres:?}"
        );
    }
}

#[tokio::test(start_paused = true)]
async fn elige_un_lider_y_confirma_por_mayoria() {
    let cluster = ClusterTokio::arrancar(REPLICAS, 42, ConfigRaft::default());
    cluster
        .esperar_lider(Duration::from_secs(2))
        .await
        .expect("hay líder en menos de 2 s");
    for n in 1..=5 {
        cluster.proponer(plan(n), PLAZO).await.expect("confirmado");
    }
    assert_eq!(
        comandos(cluster.log_confirmado()),
        (1..=5).map(plan).collect::<Vec<_>>()
    );
    un_lider_por_termino(&cluster);
    cluster.apagar().await;
}

#[tokio::test(start_paused = true)]
async fn cae_el_lider_hay_otro_en_menos_de_2_s_y_no_se_pierde_nada() {
    for semilla in 1..=20 {
        let cluster = ClusterTokio::arrancar(REPLICAS, semilla, ConfigRaft::default());
        cluster.esperar_lider(PLAZO).await.expect("líder inicial");
        for n in 1..=3 {
            cluster.proponer(plan(n), PLAZO).await.expect("confirmado");
        }
        let antes = cluster.log_confirmado();
        let viejo = cluster.tumbar_lider().expect("había líder");
        let caida = Instant::now();
        sleep(Duration::from_millis(1)).await;
        let nuevo = cluster.esperar_lider(PLAZO).await.expect("nuevo líder");
        assert_ne!(nuevo, viejo, "semilla {semilla}");
        assert!(
            caida.elapsed() < Duration::from_secs(2),
            "semilla {semilla}: {:?} sin líder",
            caida.elapsed()
        );
        cluster
            .proponer(plan(4), PLAZO)
            .await
            .expect("confirma con el líder nuevo");
        assert!(
            cluster.log_confirmado().starts_with(&antes),
            "semilla {semilla}: se perdió algo confirmado"
        );
        un_lider_por_termino(&cluster);
        cluster.apagar().await;
    }
}

#[tokio::test(start_paused = true)]
async fn con_particion_3_2_solo_la_mayoria_confirma() {
    let cluster = ClusterTokio::arrancar(REPLICAS, 7, ConfigRaft::default());
    let lider = cluster.esperar_lider(PLAZO).await.expect("líder");
    let companero = (lider + 1) % REPLICAS;
    let mayoria: Vec<usize> = (0..REPLICAS)
        .filter(|id| *id != lider && *id != companero)
        .collect();
    cluster.particionar(vec![vec![lider, companero], mayoria]);
    sleep(Duration::from_secs(2)).await;
    cluster
        .proponer(plan(7), PLAZO)
        .await
        .expect("la mayoría elige líder y confirma");
    let nuevo = cluster.lider().expect("líder de la mayoría");
    assert_ne!(nuevo, lider);
    assert!(nuevo != companero, "el líder nuevo es de la mayoría");
    cluster.sanar();
    sleep(Duration::from_secs(1)).await;
    let vistas = cluster.vistas();
    assert!(
        comandos(vistas[lider].log_confirmado.clone()).contains(&plan(7)),
        "la minoría se pone al día al sanar"
    );
    un_lider_por_termino(&cluster);
    cluster.apagar().await;
}

#[tokio::test(start_paused = true)]
async fn corrida_larga_sin_perdida_ni_duplicados() {
    let cluster = ClusterTokio::arrancar(REPLICAS, 3, ConfigRaft::default());
    cluster.esperar_lider(PLAZO).await.expect("líder");
    for n in 1..=300 {
        cluster.proponer(plan(n), PLAZO).await.expect("confirmado");
    }
    sleep(Duration::from_millis(200)).await;
    let esperado: Vec<Comando> = (1..=300).map(plan).collect();
    for vista in cluster.vistas() {
        assert_eq!(
            comandos(vista.log_confirmado),
            esperado,
            "réplica {}",
            vista.id
        );
    }
    cluster.apagar().await;
}

#[tokio::test(start_paused = true)]
async fn caos_con_semilla_nunca_da_dos_lideres_en_un_termino() {
    let mut terminos_con_lider = 0;
    for semilla in 1..=30 {
        let cluster = ClusterTokio::arrancar(REPLICAS, semilla, ConfigRaft::default());
        let mut azar = Azar::con_semilla(semilla * 7919);
        let mut caidas = Vec::new();
        for _ in 0..40 {
            sleep(Duration::from_millis(100)).await;
            match azar.entre(0, 5) {
                0 if caidas.len() < 2 => {
                    let id = azar.entre(0, REPLICAS as u64) as usize;
                    cluster.tumbar(id);
                    caidas.push(id);
                }
                1 => caidas.drain(..).for_each(|id| cluster.levantar(id)),
                2 => {
                    let corte = azar.entre(1, REPLICAS as u64) as usize;
                    cluster.particionar(vec![(0..corte).collect(), (corte..REPLICAS).collect()]);
                }
                3 => cluster.sanar(),
                _ => {
                    let _ = cluster
                        .proponer(plan(semilla as u32), Duration::from_millis(300))
                        .await;
                }
            }
        }
        un_lider_por_termino(&cluster);
        terminos_con_lider += cluster.lideres_por_termino().len();
        let confirmado = cluster.log_confirmado();
        for vista in cluster.vistas() {
            assert_eq!(
                vista.log_confirmado,
                confirmado[..vista.confirmado],
                "semilla {semilla}, réplica {}",
                vista.id
            );
        }
        cluster.apagar().await;
    }
    // El caos sí provoca cambios de líder (si no, la prueba no probaría nada).
    assert!(
        terminos_con_lider > 60,
        "solo {terminos_con_lider} términos con líder en 30 corridas"
    );
}

#[tokio::test(start_paused = true)]
async fn da_lo_mismo_que_el_simulador() {
    let mut simulado = Cluster::nuevo(REPLICAS, 11, ConfigRaft::default());
    let concurrente = ClusterTokio::arrancar(REPLICAS, 11, ConfigRaft::default());
    for n in 1..=20 {
        simulado.proponer(plan(n), 3_000).expect("simulador");
        concurrente.proponer(plan(n), PLAZO).await.expect("tokio");
    }
    assert_eq!(
        comandos(concurrente.log_confirmado()),
        comandos(simulado.log_confirmado())
    );
    concurrente.apagar().await;
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn sin_bloqueos_con_hilos_reales() {
    let cluster = ClusterTokio::arrancar(REPLICAS, 5, ConfigRaft::default());
    cluster.esperar_lider(PLAZO).await.expect("líder");
    for n in 1..=50 {
        cluster
            .proponer(plan(n), PLAZO)
            .await
            .expect("confirmado con hilos reales");
    }
    assert_eq!(
        comandos(cluster.log_confirmado()),
        (1..=50).map(plan).collect::<Vec<_>>()
    );
    un_lider_por_termino(&cluster);
    tokio::time::timeout(Duration::from_secs(5), cluster.apagar())
        .await
        .expect("las tareas terminan sin bloquearse");
}
