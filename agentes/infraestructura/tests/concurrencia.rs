//! Infraestructura sobre `tokio` con canales `mpsc`: muchos emisores ordenan cierres a la vez y
//! el agente, único dueño de su estado, los atiende de a uno desde su bandeja.
mod comun;
use agente_infraestructura::{auditar, Infraestructura};
use comun::{doctrina, mapa, orden};
use lima_contratos::{Agente, Contexto, Emisor, Evento, Mensaje};
use std::collections::BTreeMap;
use std::sync::Arc;
use tokio::sync::mpsc;

const EMISORES: [Emisor; 4] = [Emisor::Mml, Emisor::Atu, Emisor::Pnp, Emisor::Distrito];

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn ordenes_concurrentes_sobre_las_mismas_calles_dan_un_solo_cierre_por_calle() {
    let (mapa, doctrina) = (Arc::new(mapa()), Arc::new(doctrina()));
    let (bandeja_tx, mut bandeja) = mpsc::channel::<Mensaje>(8);
    let (salida_tx, mut salida) = mpsc::unbounded_channel::<Mensaje>();

    let agente = tokio::spawn(async move {
        let mut infraestructura = Infraestructura::default();
        while let Some(mensaje) = bandeja.recv().await {
            let ctx = Contexto { ahora_s: mensaje.t, mapa: &mapa, doctrina: &doctrina };
            salida_tx.send(mensaje.clone()).expect("registro");
            for evento in infraestructura.manejar(&mensaje, &ctx) {
                salida_tx.send(Mensaje { t: mensaje.t, origen: "infraestructura".into(), evento }).expect("registro");
            }
        }
        infraestructura
    });

    // 8 tareas × 50 órdenes sobre 20 aristas (3 no existen): todas las calles reciben varias.
    let mut tareas = Vec::new();
    for tarea in 0..8u32 {
        let tx = bandeja_tx.clone();
        tareas.push(tokio::spawn(async move {
            for k in 0..50u32 {
                let evento = orden((tarea * 7 + k) % 20, None, EMISORES[(tarea % 4) as usize]);
                tx.send(Mensaje { t: 1.0, origen: format!("emisor-{tarea}"), evento }).await.expect("bandeja");
            }
        }));
    }
    for tarea in tareas {
        tarea.await.expect("emisor");
    }
    drop(bandeja_tx);
    let infraestructura = agente.await.expect("el agente no entra en pánico");

    let mut registro = Vec::new();
    while let Some(mensaje) = salida.recv().await {
        registro.push(mensaje);
    }
    let mut cierres: BTreeMap<u32, usize> = BTreeMap::new();
    for mensaje in &registro {
        if let Evento::CalleCerrada { arista, .. } = &mensaje.evento {
            *cierres.entry(arista.0).or_default() += 1;
        }
    }
    assert_eq!(registro.len(), 400 + 17, "400 órdenes y un cierre por cada una de las 17 calles");
    assert_eq!(cierres.keys().copied().collect::<Vec<_>>(), (0..17).collect::<Vec<_>>());
    assert!(cierres.values().all(|&veces| veces == 1), "ninguna calle se cierra dos veces");
    assert_eq!(infraestructura.red().expect("red").cerradas().len(), 17);
    assert_eq!(auditar(&registro), Ok(()));
}
