use std::{
    io::{Read, Write},
    net::TcpListener,
    thread::{self, JoinHandle},
    time::Duration,
};

pub fn servidor(estado: &str, cuerpo: String, cabeceras: &str) -> (String, JoinHandle<String>) {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let base = format!("http://{}/v1", listener.local_addr().unwrap());
    let respuesta = format!(
        "HTTP/1.1 {estado}\r\nContent-Length: {}\r\nConnection: close\r\n{cabeceras}\r\n{cuerpo}",
        cuerpo.len()
    );
    let hijo = thread::spawn(move || {
        let (mut s, _) = listener.accept().unwrap();
        s.set_read_timeout(Some(Duration::from_secs(3))).unwrap();
        let mut datos = Vec::new();
        let mut buf = [0; 1024];
        let (mut header, mut total) = (None, usize::MAX);
        while datos.len() < total {
            let n = s.read(&mut buf).unwrap();
            if n == 0 {
                break;
            }
            datos.extend_from_slice(&buf[..n]);
            if header.is_none() {
                if let Some(i) = datos.windows(4).position(|w| w == b"\r\n\r\n") {
                    let texto = String::from_utf8_lossy(&datos[..i]);
                    let largo = texto
                        .lines()
                        .find_map(|l| {
                            l.to_lowercase()
                                .strip_prefix("content-length:")
                                .map(|v| v.trim().parse::<usize>().unwrap())
                        })
                        .unwrap_or(0);
                    header = Some(i + 4);
                    total = i + 4 + largo;
                }
            }
        }
        s.write_all(respuesta.as_bytes()).unwrap();
        String::from_utf8(datos).unwrap()
    });
    (base, hijo)
}
