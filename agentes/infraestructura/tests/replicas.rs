//! Hito 5: el estado de las calles se reconstruye solo con el log de eventos, así que cualquier
//! réplica que reciba ese log (lo replica E7) termina igual que la central.
mod comun;
use agente_infraestructura::{Infraestructura, RedVial};
use comun::{doctrina, mapa, orden};
use lima_contratos::{AristaId, Emisor, Evento, Mensaje};
use lima_simulador::Simulador;
use proptest::prelude::*;

fn registro_de_la_central() -> (Vec<Mensaje>, Vec<u32>) {
    let (mapa, doctrina) = (mapa(), doctrina());
    let mut sim = Simulador::nuevo(&mapa, &doctrina, 5.0, 200.0);
    sim.registrar(Box::new(Infraestructura::default()));
    let entradas =
        [(5.0, 8, None), (5.0, 16, None), (20.0, 7, Some(60.0)), (30.0, 3, Some(500.0)), (40.0, 7, Some(10.0))];
    for (t, arista, duracion) in entradas {
        sim.inyectar(Mensaje { t, origen: "simulador".into(), evento: orden(arista, duracion, Emisor::Mml) });
    }
    (sim.ejecutar().expect("simulación"), vec![3, 8, 16]) // la 7 se reabre a los 80 s
}

#[test]
fn cinco_replicas_que_aplican_el_mismo_log_quedan_iguales_a_la_central() {
    let (registro, cerradas_al_final) = registro_de_la_central();
    let mapa = mapa();
    let mut replicas: Vec<RedVial> = (0..5).map(|_| RedVial::desde_mapa(&mapa)).collect();
    for mensaje in &registro {
        for replica in replicas.iter_mut() {
            replica.aplicar(&mensaje.evento).expect("evento del log");
        }
    }
    for replica in &replicas {
        assert_eq!(replica.cerradas().iter().map(|a| a.0).collect::<Vec<_>>(), cerradas_al_final);
        assert_eq!(replica.instantanea(), replicas[0].instantanea());
    }
}

#[test]
fn aplicar_el_log_con_eventos_repetidos_da_el_mismo_estado() {
    let (registro, cerradas_al_final) = registro_de_la_central();
    let mapa = mapa();
    let mut una_vez = RedVial::desde_mapa(&mapa);
    let mut repetido = RedVial::desde_mapa(&mapa);
    for mensaje in &registro {
        una_vez.aplicar(&mensaje.evento).expect("evento del log");
        for _ in 0..3 {
            repetido.aplicar(&mensaje.evento).expect("evento repetido");
        }
    }
    assert_eq!(una_vez.instantanea(), repetido.instantanea());
    assert_eq!(repetido.cerradas().iter().map(|a| a.0).collect::<Vec<_>>(), cerradas_al_final);
}

fn evento_de_calle(arista: u32, cierra: bool) -> Evento {
    if !cierra {
        return Evento::CalleReabierta { arista: AristaId(arista) };
    }
    let (motivo, emisor) = ("p".to_string(), Emisor::Mml);
    Evento::CalleCerrada { arista: AristaId(arista), motivo, emisor, latencia_s: 45.0, confiabilidad: 0.9 }
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(1000))]

    /// Cualquier log de cierres y reaperturas (también inválido o con aristas inexistentes) da el
    /// mismo estado si cada evento se entrega una vez o varias: una réplica que recibe un reenvío no
    /// diverge. Las calles cerradas al final son las de su último evento.
    #[test]
    fn aplicar_un_log_es_idempotente(log in prop::collection::vec((0u32..20, any::<bool>(), 1usize..4), 0..80)) {
        let mapa = mapa();
        let (mut una_vez, mut repetido) = (RedVial::desde_mapa(&mapa), RedVial::desde_mapa(&mapa));
        let mut ultimo = std::collections::BTreeMap::new();
        for (arista, cierra, veces) in log {
            let evento = evento_de_calle(arista, cierra);
            let primero = una_vez.aplicar(&evento);
            for _ in 0..veces {
                prop_assert_eq!(repetido.aplicar(&evento).is_ok(), primero.is_ok());
            }
            if (arista as usize) < mapa.aristas.len() { ultimo.insert(arista, cierra); }
        }
        prop_assert_eq!(una_vez.instantanea(), repetido.instantanea());
        let esperadas: Vec<u32> = ultimo.into_iter().filter(|&(_, cierra)| cierra).map(|(a, _)| a).collect();
        prop_assert_eq!(repetido.cerradas().iter().map(|a| a.0).collect::<Vec<_>>(), esperadas);
    }
}
