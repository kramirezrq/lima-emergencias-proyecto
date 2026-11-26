use agente_consenso::{Cluster, Comando, ConfigRaft};
use lima_contratos::PlanId;

#[test]
fn muestra_traza_al_iniciar_eleccion() {
    let subscriber = tracing_subscriber::fmt()
        .with_max_level(tracing::Level::DEBUG)
        .with_target(false)
        .finish();

    let _guard = tracing::subscriber::set_default(subscriber);

    let mut cluster = Cluster::nuevo(5, 42, ConfigRaft::default());

    for _ in 0..1000 {
        if cluster.lider().is_some() {
            break;
        }

        cluster.paso();
    }

    assert!(cluster.lider().is_some(), "El cluster debe elegir un lider");

    let confirmacion = cluster
        .proponer(
            Comando::AprobarPlan {
                plan_id: PlanId(999),
            },
            3000,
        )
        .expect("La operacion debe confirmarse");

    assert!(cluster.confirmado() >= confirmacion.indice);

    let lider_anterior = cluster.lider().expect("Debe existir un líder");

    cluster.tumbar_lider().expect("Debe caer el líder");

    for _ in 0..1000 {
        cluster.paso();

        if let Some(nuevo_lider) = cluster.lider() {
            if nuevo_lider != lider_anterior {
                break;
            }
        }
    }

    let nuevo_lider = cluster.lider().expect("Debe elegirse un nuevo líder");

    assert_ne!(
        lider_anterior, nuevo_lider,
        "El nuevo líder debe ser diferente del que cayó"
    );
}
