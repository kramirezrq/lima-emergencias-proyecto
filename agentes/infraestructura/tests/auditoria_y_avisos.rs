//! Auditoría estricta del registro y datos de calidad del aviso de cada emisor.
mod comun;
use agente_infraestructura::{auditar, calidad_del_aviso, ErrorDeCalles};
use comun::{mapa, orden, Banco};
use lima_contratos::{AristaId, Emisor, Evento, Mensaje};

fn m(evento: Evento) -> Mensaje {
    Mensaje { t: 0.0, origen: "x".into(), evento }
}

fn cerrada(arista: u32) -> Evento {
    let (motivo, emisor) = ("x".to_string(), Emisor::Mml);
    Evento::CalleCerrada { arista: AristaId(arista), motivo, emisor, latencia_s: 45.0, confiabilidad: 0.9 }
}

fn reabierta(arista: u32) -> Evento {
    Evento::CalleReabierta { arista: AristaId(arista) }
}

#[test]
fn un_cierre_tras_una_reapertura_necesita_una_orden_nueva() {
    let base = [m(orden(7, None, Emisor::Mml)), m(cerrada(7)), m(reabierta(7))];
    let sin_orden: Vec<Mensaje> = base.iter().cloned().chain([m(cerrada(7))]).collect();
    assert_eq!(auditar(&sin_orden), Err(ErrorDeCalles::CierreSinOrden(7)));
    let con_orden: Vec<Mensaje> = base.iter().cloned().chain([m(orden(7, None, Emisor::Pnp)), m(cerrada(7))]).collect();
    assert_eq!(auditar(&con_orden), Ok(()));
}

#[test]
fn un_cierre_duplicado_es_un_error() {
    let registro = [m(orden(7, None, Emisor::Mml)), m(cerrada(7)), m(orden(7, None, Emisor::Atu)), m(cerrada(7))];
    assert_eq!(auditar(&registro), Err(ErrorDeCalles::CierreDuplicado(7)));
}

#[test]
fn una_orden_sobre_calle_cerrada_no_autoriza_un_cierre_posterior() {
    let registro = [
        m(orden(7, None, Emisor::Mml)),
        m(cerrada(7)),
        m(orden(7, Some(5.0), Emisor::Atu)), // prórroga: no se publica nada
        m(reabierta(7)),
        m(cerrada(7)), // sin orden nueva
    ];
    assert_eq!(auditar(&registro), Err(ErrorDeCalles::CierreSinOrden(7)));
}

#[test]
fn el_registro_real_del_agente_pasa_la_auditoria_estricta() {
    let mut banco = Banco::nuevo(mapa());
    let mut registro = Vec::new();
    let entregar = |banco: &mut Banco, registro: &mut Vec<Mensaje>, t: f64, evento: Option<Evento>| {
        let salida = match evento {
            Some(evento) => {
                registro.push(Mensaje { t, origen: "simulador".into(), evento: evento.clone() });
                banco.enviar(t, evento)
            }
            None => banco.tick(t),
        };
        registro.extend(salida.into_iter().map(|e| Mensaje { t, origen: "infraestructura".into(), evento: e }));
    };
    entregar(&mut banco, &mut registro, 1.0, Some(orden(7, Some(10.0), Emisor::Mml)));
    entregar(&mut banco, &mut registro, 2.0, Some(orden(7, Some(50.0), Emisor::Atu))); // prórroga
    entregar(&mut banco, &mut registro, 3.0, Some(orden(99, None, Emisor::Pnp))); // inexistente
    entregar(&mut banco, &mut registro, 60.0, None); // tick: vence la prórroga y se reabre
    entregar(&mut banco, &mut registro, 70.0, Some(orden(7, None, Emisor::Distrito)));
    assert_eq!(registro.iter().filter(|x| matches!(x.evento, Evento::CalleCerrada { .. })).count(), 2);
    assert_eq!(auditar(&registro), Ok(()));
}

#[test]
fn cada_emisor_publica_su_latencia_y_una_confiabilidad_entre_0_y_1() {
    for (k, emisor) in [Emisor::Mml, Emisor::Atu, Emisor::Pnp, Emisor::Distrito].into_iter().enumerate() {
        let mut banco = Banco::nuevo(mapa());
        let salida = banco.enviar(10.0, orden(k as u32, None, emisor));
        let (latencia, confiabilidad) = calidad_del_aviso(emisor);
        assert!(latencia > 0.0 && (0.0..=1.0).contains(&confiabilidad), "{emisor:?}");
        let Some(Evento::CalleCerrada { latencia_s, confiabilidad: c, emisor: e, .. }) = salida.first() else {
            panic!("{emisor:?} no produjo CalleCerrada");
        };
        assert_eq!((*latencia_s, *c, *e), (latencia, confiabilidad, emisor));
    }
}
