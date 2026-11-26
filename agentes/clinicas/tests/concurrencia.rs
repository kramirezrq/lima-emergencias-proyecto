//! Concurrencia: muchos hilos peleando por las mismas camas, usando el puerto `AlmacenDeCamas`.
mod comun;
use agente_clinicas::ManijaDeCamas;
use comun::libres;
use lima_contratos::puertos::AlmacenDeCamas;
use lima_contratos::Especialidad;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Barrier;
use std::thread;

/// 8 hilos por 1 sola UCI, 1 000 veces: siempre gana exactamente uno.
#[test]
fn la_ultima_cama_la_gana_uno_solo() {
    for _ in 0..1_000 {
        let camas = ManijaDeCamas::nueva(libres(1, 0, 0));
        let ganadores = AtomicUsize::new(0);
        let barrera = Barrier::new(8);
        thread::scope(|s| {
            for _ in 0..8 {
                let mut mia = camas.clone(); // cada hilo con su manija (`&mut self` del puerto)
                let (g, b) = (&ganadores, &barrera);
                s.spawn(move || {
                    b.wait();
                    if mia.reservar(Especialidad::Uci) {
                        g.fetch_add(1, Ordering::Relaxed);
                    }
                });
            }
        });
        assert_eq!(ganadores.into_inner(), 1);
        assert_eq!(camas.libres().uci, 0);
    }
}

/// Reservar y soltar a la vez nunca deja el contador fuera de [0, capacidad].
#[test]
fn reservar_y_soltar_a_la_vez_cuadra() {
    let camas = ManijaDeCamas::nueva(libres(4, 0, 0));
    thread::scope(|s| {
        for _ in 0..8 {
            let m = camas.clone();
            s.spawn(move || {
                for _ in 0..2_000 {
                    if let Some(cama) = m.tomar(Especialidad::Uci) {
                        assert!(m.libres().uci <= 3);
                        m.soltar(&cama).expect("la solté yo, debía estar tomada");
                    }
                }
            });
        }
    });
    assert_eq!(camas.libres().uci, 4);
}

/// Demo «romper»: `cargo test -p agente-clinicas --features ingenuo --test concurrencia`.
/// La versión ingenua (leer y después escribir) entrega la misma cama a más de un hilo.
#[cfg(feature = "ingenuo")]
#[test]
fn la_version_ingenua_reserva_camas_dos_veces() {
    use agente_clinicas::Pabellon;
    let mut repetidas = 0;
    for _ in 0..500 {
        let p = Pabellon::nuevo(1);
        let barrera = Barrier::new(8);
        let ganadores: usize = thread::scope(|s| {
            let hilos: Vec<_> = (0..8)
                .map(|_| {
                    let (p, b) = (&p, &barrera);
                    s.spawn(move || {
                        b.wait();
                        p.tomar_ingenuo().is_some() as usize
                    })
                })
                .collect();
            hilos.into_iter().map(|h| h.join().unwrap()).sum()
        });
        repetidas += usize::from(ganadores > 1);
    }
    println!("corridas con la misma cama entregada a 2 o más hilos: {repetidas} de 500");
    assert!(repetidas > 0, "con suerte no chocaron; corre de nuevo");
}
