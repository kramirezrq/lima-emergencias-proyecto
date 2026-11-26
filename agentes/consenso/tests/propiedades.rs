use agente_consenso::rpc::Azar;
use agente_consenso::{Cluster, Comando, ConfigRaft};
use lima_contratos::PlanId;
use proptest::prelude::*;

const REPLICAS: usize = 5;

fn plan(n: u32) -> Comando {
    Comando::AprobarPlan { plan_id: PlanId(n) }
}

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

proptest! {
    #![proptest_config(ProptestConfig {
        cases: 100,
        .. ProptestConfig::default()
    })]

    #[test]
    fn nunca_hay_dos_lideres_en_el_mismo_termino(
        semilla in 1u64..=100_000,
        pasos in 40usize..=400
    ) {
        let mut cluster = Cluster::nuevo(
            REPLICAS,
            semilla,
            ConfigRaft::default()
        );

        let mut azar = Azar::con_semilla(semilla * 7919);

        caos(&mut cluster, &mut azar, pasos);

        for (termino, lideres) in cluster.lideres_por_termino() {
            prop_assert!(
                lideres.len() <= 1,
                "Semilla {}, termino {}, lideres {:?}",
                semilla,
                termino,
                lideres
            );
        }


        let confirmado = cluster.log_confirmado();

        for nodo in &cluster.nodos {
            let prefijo_confirmado = &confirmado[..nodo.confirmado];

            prop_assert_eq!(
                nodo.log.rango(1, nodo.confirmado),
                prefijo_confirmado,
                "Se perdio el prefijo confirmado en la replica {}",
                nodo.id
            );
        }

    }
}

#[derive(Debug, Clone, Copy)]
enum Accion {
    Avanzar(u8),
    Tumbar(usize),
    Levantar(usize),
    Particionar(usize),
    Sanar,
    Proponer(u32),
}

fn estrategia_accion() -> impl Strategy<Value = Accion> {
    prop_oneof![
        (1u8..=40).prop_map(Accion::Avanzar),
        (0usize..REPLICAS).prop_map(Accion::Tumbar),
        (0usize..REPLICAS).prop_map(Accion::Levantar),
        (1usize..REPLICAS).prop_map(Accion::Particionar),
        Just(Accion::Sanar),
        (1u32..=1000).prop_map(Accion::Proponer),
    ]
}

fn aplicar_accion(cluster: &mut Cluster, accion: Accion, caidas: &mut Vec<usize>) {
    match accion {
        Accion::Avanzar(pasos) => {
            for _ in 0..pasos {
                cluster.paso();
            }
        }

        Accion::Tumbar(id) => {
            if caidas.len() < 2 && !caidas.contains(&id) {
                cluster.tumbar(id);
                caidas.push(id);
            }
        }

        Accion::Levantar(id) => {
            if caidas.contains(&id) {
                cluster.levantar(id);
                caidas.retain(|caida| *caida != id);
            }
        }

        Accion::Particionar(corte) => {
            let grupo_a: Vec<usize> = (0..corte).collect();
            let grupo_b: Vec<usize> = (corte..REPLICAS).collect();

            cluster.particionar(&[grupo_a, grupo_b]);
        }

        Accion::Sanar => {
            cluster.sanar();
        }

        Accion::Proponer(n) => {
            if let Some(lider) = cluster.lider() {
                cluster.nodos[lider].proponer(plan(n));
            }
        }
    }
}

proptest! {
    #![proptest_config(ProptestConfig {
        cases: 100,
        .. ProptestConfig::default()
    })]

    #[test]
    fn secuencias_de_fallas_preservan_seguridad(
        semilla in 1u64..=100_000,
        acciones in prop::collection::vec(estrategia_accion(), 1..=100)
    ) {
        let mut cluster = Cluster::nuevo(
            REPLICAS,
            semilla,
            ConfigRaft::default()
        );

        for _ in 0..1_000 {
            if cluster.lider().is_some() {
                break;
            }
            cluster.paso();
        }

        prop_assert!(
            cluster.lider().is_some(),
            "No se encontro lider inicial"
        );

        let mut caidas: Vec<usize> = Vec::new();

        for accion in acciones {
            aplicar_accion(&mut cluster, accion, &mut caidas);
        }

        for _ in 0..100 {
            cluster.paso();
        }

        for (termino, lideres) in cluster.lideres_por_termino() {
            prop_assert!(
                lideres.len() <= 1,
                "Semilla {}, termino {}, lideres {:?}",
                semilla,
                termino,
                lideres
            );
        }

        let confirmado = cluster.log_confirmado();

        for nodo in &cluster.nodos {
            prop_assert!(
                nodo.confirmado <= confirmado.len(),
                "Indice confirmado invalido en replica {}",
                nodo.id
            );

            let prefijo = &confirmado[..nodo.confirmado];

            prop_assert_eq!(
                nodo.log.rango(1, nodo.confirmado),
                prefijo,
                "Prefijo confirmado inconsistente en replica {}, semilla {}",
                nodo.id,
                semilla
            );
        }
    }
}
