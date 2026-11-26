//! Hito 5: si cae la central, una Infraestructura recuperada del log replicado continúa igual que
//! la original. El log es el que E7 debería replicar: `OrdenCierre`, `CalleCerrada` y
//! `CalleReabierta` en orden causal, con su `t`.
mod comun;
use agente_infraestructura::{auditar, Infraestructura, RedVial};
use comun::{doctrina, mapa, orden};
use lima_contratos::{Agente, Contexto, Doctrina, Emisor, Evento, MapaDeLima, Mensaje};
use proptest::prelude::*;

#[derive(Debug, Clone)]
enum Paso {
    Orden(u32, Option<f64>, Emisor),
    Tick,
}

fn paso() -> impl Strategy<Value = Paso> {
    let duracion = prop_oneof![Just(None), (1.0f64..120.0).prop_map(Some), Just(Some(-1.0))];
    let emisor = prop::sample::select(vec![Emisor::Mml, Emisor::Atu, Emisor::Pnp, Emisor::Distrito]);
    prop_oneof![2 => (0u32..20, duracion, emisor).prop_map(|(a, d, e)| Paso::Orden(a, d, e)), 3 => Just(Paso::Tick)]
}

/// Ejecuta un paso a la hora `t` y deja en `registro` lo que entra y lo que sale, en orden causal.
fn ejecutar(agente: &mut Infraestructura, paso: &Paso, t: f64, mapa: &MapaDeLima, d: &Doctrina) -> Vec<Mensaje> {
    let ctx = Contexto { ahora_s: t, mapa, doctrina: d };
    let sobre = |origen: &str, evento: Evento| Mensaje { t, origen: origen.into(), evento };
    let (mut salida, eventos) = match paso {
        Paso::Orden(arista, duracion, emisor) => {
            let entrada = sobre("simulador", orden(*arista, *duracion, *emisor));
            let eventos = agente.manejar(&entrada, &ctx);
            (vec![entrada], eventos)
        }
        Paso::Tick => (Vec::new(), agente.al_tick(&ctx)),
    };
    salida.extend(eventos.into_iter().map(|e| sobre("infraestructura", e)));
    salida
}

fn eventos_de_calle(registro: &[Mensaje]) -> Vec<Evento> {
    let es_de_calle = |m: &&Mensaje| matches!(m.evento, Evento::CalleCerrada { .. } | Evento::CalleReabierta { .. });
    registro.iter().filter(es_de_calle).map(|m| m.evento.clone()).collect()
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(1000))]

    /// Se corta el log en cualquier paso (o justo entre una `OrdenCierre` y su `CalleCerrada`), se
    /// recupera un agente nuevo con ese log y se le dan los pasos que faltan. Debe publicar los
    /// mismos cierres y reaperturas que la original, sin duplicar ninguno, y quedar con la misma red.
    #[test]
    fn la_infraestructura_recuperada_continua_igual_que_la_original(
        pasos in prop::collection::vec(paso(), 1..50), corte in any::<prop::sample::Index>(), entre_orden_y_cierre in any::<bool>(),
    ) {
        let (mapa, d) = (mapa(), doctrina());
        let corte = corte.index(pasos.len() + 1);
        let instante = |k: usize| 5.0 * k as f64;
        let (mut original, mut registro, mut log_corte) = (Infraestructura::default(), Vec::new(), Vec::new());
        for (k, paso) in pasos.iter().enumerate() {
            let salida = ejecutar(&mut original, paso, instante(k), &mapa, &d);
            if k + 1 == corte && entre_orden_y_cierre && matches!(paso, Paso::Orden(..)) {
                log_corte = registro.iter().cloned().chain(salida.first().cloned()).collect();
            } else if k + 1 == corte {
                log_corte = registro.iter().cloned().chain(salida.iter().cloned()).collect();
            }
            registro.extend(salida);
        }
        let mut recuperada = Infraestructura::recuperar(&mapa, &log_corte);
        let mut continuado = log_corte.clone();
        for (k, paso) in pasos.iter().enumerate().skip(corte) {
            continuado.extend(ejecutar(&mut recuperada, paso, instante(k), &mapa, &d));
        }
        // 40 ticks más: los cierres que siguen vigentes deben vencer a la misma hora en las dos.
        for k in pasos.len()..pasos.len() + 40 {
            registro.extend(ejecutar(&mut original, &Paso::Tick, instante(k), &mapa, &d));
            continuado.extend(ejecutar(&mut recuperada, &Paso::Tick, instante(k), &mapa, &d));
        }
        prop_assert_eq!(auditar(&registro), Ok(()));
        prop_assert_eq!(auditar(&continuado), Ok(()), "la recuperada no debe duplicar ni inventar cierres");
        let (a, b) = (eventos_de_calle(&registro), eventos_de_calle(&continuado));
        prop_assert_eq!(a.len(), b.len());
        let orden_estable = |mut v: Vec<Evento>| { v.sort_by_key(|e| format!("{e:?}")); v };
        prop_assert_eq!(orden_estable(a), orden_estable(b));
        // Sin ninguna orden el agente original aún no armó su red: equivale a la del mapa.
        let foto = |a: &Infraestructura| a.red().map_or_else(|| RedVial::desde_mapa(&mapa).instantanea(), RedVial::instantanea);
        prop_assert_eq!(foto(&original), foto(&recuperada));
    }
}

#[test]
fn sin_las_ordenes_en_el_log_la_replica_no_sabe_cuando_reabrir() {
    let (mapa, d) = (mapa(), doctrina());
    let mut original = Infraestructura::default();
    let registro = ejecutar(&mut original, &Paso::Orden(7, Some(60.0), Emisor::Mml), 20.0, &mapa, &d);
    let solo_eventos_de_calle: Vec<Mensaje> =
        registro.iter().filter(|m| matches!(m.evento, Evento::CalleCerrada { .. })).cloned().collect();
    assert!(RedVial::desde_registro(&mapa, &solo_eventos_de_calle).vencidas(1_000.0).is_empty(), "nunca vence");
    let con_ordenes = RedVial::desde_registro(&mapa, &registro);
    assert_eq!(con_ordenes.vencidas(79.0), vec![]);
    assert_eq!(con_ordenes.vencidas(80.0), vec![lima_contratos::AristaId(7)], "vence a t = 20 + 60");
}

#[test]
fn una_orden_sin_su_cierre_en_el_log_se_reejecuta_una_sola_vez() {
    let (mapa, d) = (mapa(), doctrina());
    let solo_la_orden =
        vec![Mensaje { t: 20.0, origen: "simulador".into(), evento: orden(7, Some(60.0), Emisor::Pnp) }];
    let mut recuperada = Infraestructura::recuperar(&mapa, &solo_la_orden);
    let primero = ejecutar(&mut recuperada, &Paso::Tick, 25.0, &mapa, &d);
    assert!(matches!(primero.as_slice(), [Mensaje { evento: Evento::CalleCerrada { emisor: Emisor::Pnp, .. }, .. }]));
    assert!(ejecutar(&mut recuperada, &Paso::Tick, 30.0, &mapa, &d).is_empty(), "no se repite");
    let reapertura = ejecutar(&mut recuperada, &Paso::Tick, 80.0, &mapa, &d);
    assert!(matches!(reapertura.as_slice(), [Mensaje { evento: Evento::CalleReabierta { .. }, .. }]));
}
