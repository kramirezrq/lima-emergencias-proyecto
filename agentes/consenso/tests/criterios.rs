//! Criterios de aceptación de docs/agentes/E7-consenso.md, uno por prueba.
use agente_consenso::rpc::Azar;
use agente_consenso::{Cluster, Comando, ConfigRaft};
use lima_contratos::PlanId;

const REPLICAS: usize = 5;

fn plan(n: u32) -> Comando {
    Comando::AprobarPlan { plan_id: PlanId(n) }
}

fn esperar_lider(cluster: &mut Cluster) -> usize {
    for _ in 0..1_000 {
        if let Some(lider) = cluster.lider() {
            return lider;
        }
        cluster.paso();
    }
    panic!("no hubo líder en 10 s simulados");
}

/// Caos con semilla: caídas, regresos, particiones y comandos al azar.
fn caos(cluster: &mut Cluster, azar: &mut Azar, pasos: usize) {
    let mut caidas: Vec<usize> = Vec::new();
    for k in 0..pasos {
        cluster.paso();
        if k % 40 != 0 {
            continue;
        }
        match azar.entre(0, 5) {
            0 if caidas.len() < 2 => {
                let id = azar.entre(0, REPLICAS as u64) as usize;
                cluster.tumbar(id);
                caidas.push(id);
            }
            1 => caidas.drain(..).for_each(|id| cluster.levantar(id)),
            2 => {
                let corte = azar.entre(1, REPLICAS as u64) as usize;
                cluster.particionar(&[(0..corte).collect(), (corte..REPLICAS).collect()]);
            }
            3 => cluster.sanar(),
            _ => {
                if let Some(lider) = cluster.lider() {
                    cluster.nodos[lider].proponer(plan(k as u32));
                }
            }
        }
    }
}

#[test]
fn a_lo_mas_un_lider_por_termino_en_1000_ejecuciones() {
    let mut terminos_con_lider = 0;
    for semilla in 1..=1_000 {
        let mut cluster = Cluster::nuevo(REPLICAS, semilla, ConfigRaft::default());
        let mut azar = Azar::con_semilla(semilla * 7919);
        caos(&mut cluster, &mut azar, 400);
        terminos_con_lider += cluster.lideres_por_termino().len();
        for (termino, lideres) in cluster.lideres_por_termino() {
            assert!(
                lideres.len() <= 1,
                "semilla {semilla}: término {termino} con líderes {lideres:?}"
            );
        }
        // Seguridad del log: lo confirmado es el mismo prefijo en todas las réplicas.
        let confirmado = cluster.log_confirmado();
        for nodo in &cluster.nodos {
            assert_eq!(
                nodo.log.rango(1, nodo.confirmado),
                confirmado[..nodo.confirmado],
                "semilla {semilla}, réplica {}",
                nodo.id
            );
        }
    }
    // El caos sí provoca cambios de líder (si no, la prueba no probaría nada).
    assert!(
        terminos_con_lider > 2_000,
        "solo {terminos_con_lider} términos con líder en 1000 ejecuciones"
    );
}

#[test]
fn nuevo_lider_en_menos_de_2_s_tras_caer_el_actual() {
    for semilla in 1..=200 {
        let mut cluster = Cluster::nuevo(REPLICAS, semilla, ConfigRaft::default());
        let viejo = esperar_lider(&mut cluster);
        let termino_viejo = cluster.nodos[viejo].termino;
        let caida_ms = cluster.reloj_ms;
        cluster.tumbar(viejo);
        let nuevo = esperar_lider(&mut cluster);
        let demora = cluster.reloj_ms - caida_ms;
        assert_ne!(nuevo, viejo);
        assert!(cluster.nodos[nuevo].termino > termino_viejo);
        assert!(demora < 2_000, "semilla {semilla}: {demora} ms sin líder");
    }
}

#[test]
fn ninguna_entrada_confirmada_se_pierde() {
    for semilla in 1..=100 {
        let mut cluster = Cluster::nuevo(REPLICAS, semilla, ConfigRaft::default());
        for n in 1..=3 {
            cluster.proponer(plan(n), 3_000).expect("confirmado");
        }
        let antes = cluster.log_confirmado();
        cluster.tumbar_lider();
        cluster
            .proponer(plan(4), 3_000)
            .expect("confirmado con el líder nuevo");
        let nuevo = cluster.lider().expect("líder nuevo");
        let log_nuevo = cluster.nodos[nuevo].log.rango(1, antes.len());
        assert_eq!(
            log_nuevo, antes,
            "semilla {semilla}: el líder nuevo perdió entradas"
        );
    }
}

#[test]
fn con_particion_3_2_solo_la_mayoria_confirma() {
    let mut cluster = Cluster::nuevo(REPLICAS, 42, ConfigRaft::default());
    let lider = esperar_lider(&mut cluster);
    let companero = (lider + 1) % REPLICAS;
    let mayoria: Vec<usize> = (0..REPLICAS)
        .filter(|id| *id != lider && *id != companero)
        .collect();
    cluster.particionar(&[vec![lider, companero], mayoria]);

    // La minoría acepta el comando en su log, pero no puede confirmarlo.
    cluster.nodos[lider]
        .proponer(plan(99))
        .expect("sigue creyéndose líder");
    let hasta = cluster.reloj_ms + 2_000;
    cluster.avanzar_hasta(hasta);
    assert!(!cluster
        .log_confirmado()
        .iter()
        .any(|e| e.comando == plan(99)));

    // La mayoría elige otro líder y sí confirma.
    cluster
        .proponer(plan(7), 3_000)
        .expect("la mayoría confirma");
    assert!(cluster
        .log_confirmado()
        .iter()
        .any(|e| e.comando == plan(7)));

    // Al sanar, la minoría se pone al día y lo de la minoría se descarta.
    cluster.sanar();
    let hasta = cluster.reloj_ms + 2_000;
    cluster.avanzar_hasta(hasta);
    assert!(!cluster
        .log_confirmado()
        .iter()
        .any(|e| e.comando == plan(99)));
    assert!(cluster.nodos[lider]
        .log
        .rango(1, cluster.nodos[lider].confirmado)
        .iter()
        .any(|e| e.comando == plan(7)));
}

#[test]
fn con_timeouts_iguales_hay_voto_dividido_y_se_resuelve() {
    let config = ConfigRaft {
        timeouts_iguales: true,
        ..ConfigRaft::default()
    };
    let mut cluster = Cluster::nuevo(REPLICAS, 42, config);
    cluster.avanzar_hasta(200);
    assert!(
        cluster.nodos.iter().all(|n| n.termino == 1),
        "todas se postularon a la vez"
    );
    assert!(
        cluster.lider().is_none(),
        "nadie junta mayoría: voto dividido"
    );
    esperar_lider(&mut cluster);
    assert!(!cluster.lideres_por_termino().contains_key(&1));
}

#[test]
fn una_replica_que_vuelve_se_pone_al_dia() {
    for semilla in 1..=100 {
        let mut cluster = Cluster::nuevo(REPLICAS, semilla, ConfigRaft::default());
        let lider = esperar_lider(&mut cluster);
        let caida = (lider + 1) % REPLICAS;
        cluster.tumbar(caida);
        for n in 1..=5 {
            cluster
                .proponer(plan(n), 3_000)
                .expect("4 de 5 siguen siendo mayoría");
        }
        assert!(
            cluster.nodos[caida].log.ultimo_indice() < cluster.confirmado(),
            "semilla {semilla}: la caída no debería tener lo nuevo"
        );
        cluster.levantar(caida);
        let hasta = cluster.reloj_ms + 1_000;
        cluster.avanzar_hasta(hasta);
        let nodo = &cluster.nodos[caida];
        assert_eq!(
            nodo.confirmado,
            cluster.confirmado(),
            "semilla {semilla}: no se puso al día"
        );
        assert_eq!(
            nodo.log.rango(1, nodo.confirmado),
            cluster.log_confirmado(),
            "semilla {semilla}"
        );
    }
}

#[test]
fn misma_semilla_misma_ejecucion() {
    let correr = || {
        let mut cluster = Cluster::nuevo(REPLICAS, 7, ConfigRaft::default());
        let mut azar = Azar::con_semilla(99);
        caos(&mut cluster, &mut azar, 400);
        (
            cluster.lideres_por_termino().clone(),
            cluster.log_confirmado(),
        )
    };
    assert_eq!(correr(), correr());
}
