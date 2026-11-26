//! Apagado limpio, no perder mensajes y tiempo virtual.

use lima_adaptadores_canales_tokio::{Configuracion, Ejecutor};
use lima_contratos::{Agente, AgenteId, Contexto, Doctrina, Evento, MapaDeLima, Mensaje, UnidadId};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Arc;

fn radio(texto: &str) -> Evento {
    Evento::MensajeRadio {
        unidad: UnidadId::nuevo("AMB-01"),
        texto: texto.into(),
    }
}

fn ejecutor(tick_s: f64, duracion_s: f64, capacidad: usize) -> Ejecutor {
    let mapa = Arc::new(
        MapaDeLima::desde_json(include_str!("../../../datos/mapa_ejemplo.json")).expect("mapa"),
    );
    let doctrina = Arc::new(
        Doctrina::desde_json(include_str!("../../../datos/doctrina.json")).expect("doctrina"),
    );
    let mut config = Configuracion::nueva(tick_s, duracion_s);
    config.capacidad_bandeja = capacidad;
    Ejecutor::nuevo(mapa, doctrina, config)
}

/// Al recibir «inicio» publica `n` eventos de radio.
struct Emisor {
    n: usize,
}
impl Agente for Emisor {
    fn id(&self) -> AgenteId {
        AgenteId::nuevo("EMISOR")
    }
    fn escucha(&self, e: &Evento) -> bool {
        matches!(e, Evento::MensajeRadio { texto, .. } if texto == "inicio")
    }
    fn manejar(&mut self, _: &Mensaje, _: &Contexto) -> Vec<Evento> {
        (0..self.n).map(|i| radio(&format!("m{i}"))).collect()
    }
}

/// Cuenta lo que recibe; sostiene un `Arc` para comprobar que la tarea se suelta al apagar.
struct Contador {
    vistos: Arc<AtomicUsize>,
    _ancla: Arc<()>,
}
impl Agente for Contador {
    fn id(&self) -> AgenteId {
        AgenteId::nuevo("CONTADOR")
    }
    fn manejar(&mut self, _: &Mensaje, _: &Contexto) -> Vec<Evento> {
        self.vistos.fetch_add(1, Ordering::SeqCst);
        Vec::new()
    }
}

/// Publica un evento en cada tick con el tiempo que le da el contexto.
struct Reloj;
impl Agente for Reloj {
    fn id(&self) -> AgenteId {
        AgenteId::nuevo("RELOJ")
    }
    fn escucha(&self, _: &Evento) -> bool {
        false
    }
    fn manejar(&mut self, _: &Mensaje, _: &Contexto) -> Vec<Evento> {
        Vec::new()
    }
    fn al_tick(&mut self, ctx: &Contexto) -> Vec<Evento> {
        vec![radio(&format!("tick {}", ctx.ahora_s))]
    }
}

fn entrada(t: f64, texto: &str) -> Mensaje {
    Mensaje {
        t,
        origen: "prueba".into(),
        evento: radio(texto),
    }
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn no_se_pierden_mensajes_con_bandeja_chica() {
    let n = 5_000;
    let vistos = Arc::new(AtomicUsize::new(0));
    let mut ej = ejecutor(1.0, 2.0, 4);
    ej.registrar(Box::new(Emisor { n }));
    ej.registrar(Box::new(Contador {
        vistos: vistos.clone(),
        _ancla: Arc::new(()),
    }));
    ej.inyectar(entrada(0.0, "inicio"));
    let registro = ej.ejecutar().await.expect("ejecución");
    assert_eq!(registro.len(), n + 1);
    // El contador ve la entrada y los n publicados por el emisor.
    assert_eq!(vistos.load(Ordering::SeqCst), n + 1);
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn apagado_limpio_suelta_a_los_agentes() {
    let ancla = Arc::new(());
    let mut ej = ejecutor(1.0, 3.0, 8);
    ej.registrar(Box::new(Contador {
        vistos: Arc::new(AtomicUsize::new(0)),
        _ancla: ancla.clone(),
    }));
    ej.inyectar(entrada(1.0, "hola"));
    assert_eq!(Arc::strong_count(&ancla), 2);
    ej.ejecutar().await.expect("ejecución");
    assert_eq!(
        Arc::strong_count(&ancla),
        1,
        "la tarea del agente sigue viva"
    );
}

#[tokio::test(start_paused = true)]
async fn el_tiempo_es_virtual_no_el_del_sistema() {
    let mut ej = ejecutor(10.0, 30.0, 8);
    ej.registrar(Box::new(Reloj));
    let antes = tokio::time::Instant::now();
    let registro = ej.ejecutar().await.expect("ejecución");
    assert_eq!(
        tokio::time::Instant::now(),
        antes,
        "no debe esperar tiempo real"
    );
    let ts: Vec<f64> = registro.iter().map(|m| m.t).collect();
    assert_eq!(ts, vec![0.0, 10.0, 20.0, 30.0]);
}

#[tokio::test]
async fn un_bucle_de_eventos_se_corta() {
    struct Eco;
    impl Agente for Eco {
        fn id(&self) -> AgenteId {
            AgenteId::nuevo("ECO")
        }
        fn manejar(&mut self, _: &Mensaje, _: &Contexto) -> Vec<Evento> {
            vec![radio("eco")]
        }
    }
    let mut ej = ejecutor(1.0, 1.0, 8);
    ej.registrar(Box::new(Eco));
    ej.inyectar(entrada(0.0, "x"));
    assert!(ej.ejecutar().await.is_err());
}
