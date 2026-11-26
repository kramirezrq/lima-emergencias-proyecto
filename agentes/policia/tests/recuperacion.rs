//! Hito 5: el estado de Policía depende solo de los mensajes que escucha y de los ticks. Una
//! réplica que vuelve a entregarle el log (cada mensaje con su `t`) retoma igual que la original.
mod comun;
use agente_policia::Policia;
use comun::{correr, doctrina, escenario, mapa};
use lima_contratos::{Agente, Contexto, Evento, Mensaje};

#[test]
fn una_policia_que_reproduce_el_log_hasta_un_corte_sigue_igual_que_la_original() {
    let (mapa, doctrina) = (mapa(), doctrina());
    for ruta in ["nuestro/patrulla_rodea_cierre_y_reapertura", "nuestro/cierre_aisla_destino_y_patrulla_espera"] {
        let e = escenario(ruta);
        let registro = correr(&e);
        let posiciones_de = |r: &[Mensaje], desde: f64| -> Vec<Mensaje> {
            r.iter().filter(|m| m.t > desde && matches!(m.evento, Evento::UnidadEn { .. })).cloned().collect()
        };
        for corte in [20.0, 60.0, 100.0] {
            let mut recuperada = Policia::con_patrullas(&e.unidades);
            let mut obtenido = Vec::new();
            let escuchados = registro.iter().filter(|m| m.origen != "policia" && recuperada.escucha(&m.evento));
            let mensajes: Vec<Mensaje> = escuchados.cloned().collect();
            for m in mensajes.iter().filter(|m| m.t <= corte) {
                recuperada.manejar(m, &Contexto { ahora_s: m.t, mapa: &mapa, doctrina: &doctrina });
            }
            let ticks = (e.duracion_s / e.tick_s) as u32;
            for k in 0..=ticks {
                let t = f64::from(k) * e.tick_s;
                if t <= corte {
                    continue;
                }
                let ctx = Contexto { ahora_s: t, mapa: &mapa, doctrina: &doctrina };
                let eventos = recuperada.al_tick(&ctx);
                obtenido.extend(eventos.into_iter().map(|evento| Mensaje { t, origen: "policia".into(), evento }));
                for m in mensajes.iter().filter(|m| m.t == t) {
                    recuperada.manejar(m, &ctx);
                }
            }
            assert_eq!(obtenido, posiciones_de(&registro, corte), "{ruta}, corte en {corte} s");
        }
    }
}
