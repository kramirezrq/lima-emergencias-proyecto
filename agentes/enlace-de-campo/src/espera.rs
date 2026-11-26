//! Espera el resultado de un puerto asincrono desde codigo sincrono, con un tope de tiempo.
use std::future::Future;
use std::pin::pin;
use std::sync::Arc;
use std::task::{Context, Poll, Wake, Waker};
use std::thread::{self, Thread};
use std::time::{Duration, Instant};

/// Tope de espera a un servicio externo (voz a texto o modelo). No afecta a la simulacion:
/// solo evita que un servicio colgado deje al agente esperando para siempre.
pub const ESPERA_MAX: Duration = Duration::from_secs(20);

/// Despierta al hilo que espera cuando el servicio tiene una respuesta.
struct Despertador(Thread);

// Lo que pide Rust para avisar que un futuro puede avanzar.
impl Wake for Despertador {
    /// Reanuda el hilo dormido.
    fn wake(self: Arc<Self>) { self.0.unpark(); }
}

/// Devuelve None si el futuro no termino dentro del tope.
/// Los puertos grabados responden al instante, asi que en las pruebas nunca se espera.
pub fn esperar<T>(futuro: impl Future<Output = T>, tope: Duration) -> Option<T> {
    let mut futuro = pin!(futuro);
    let despertador = Waker::from(Arc::new(Despertador(thread::current())));
    let mut contexto = Context::from_waker(&despertador);
    let limite = Instant::now() + tope;
    loop {
        if let Poll::Ready(valor) = futuro.as_mut().poll(&mut contexto) {
            return Some(valor);
        }
        let ahora = Instant::now();
        if ahora >= limite {
            return None;
        }
        thread::park_timeout(limite - ahora);
    }
}
