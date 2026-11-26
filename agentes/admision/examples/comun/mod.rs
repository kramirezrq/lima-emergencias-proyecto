#![allow(dead_code)]
use std::{
    future::Future,
    sync::Arc,
    task::{Context, Poll, Wake, Waker},
};
struct Despertador(std::thread::Thread);
impl Wake for Despertador {
    fn wake(self: Arc<Self>) {
        self.0.unpark();
    }
}
pub fn esperar<F: Future>(f: F) -> F::Output {
    let w = Waker::from(Arc::new(Despertador(std::thread::current())));
    let mut ctx = Context::from_waker(&w);
    let mut f = std::pin::pin!(f);
    loop {
        match f.as_mut().poll(&mut ctx) {
            Poll::Ready(r) => return r,
            Poll::Pending => std::thread::park(),
        }
    }
}
pub fn error(m: &str) -> Box<dyn std::error::Error> {
    std::io::Error::new(std::io::ErrorKind::InvalidInput, m).into()
}
pub fn variable(nombre: &str) -> Result<String, Box<dyn std::error::Error>> {
    std::env::var(nombre).map_err(|_| error(&format!("falta variable {nombre}; no publicar su valor")))
}
