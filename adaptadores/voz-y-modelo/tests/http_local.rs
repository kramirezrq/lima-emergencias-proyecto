//! Contrato HTTP offline: servidor de prueba propio, sin credenciales ni modelos reales.
use lima_adaptadores_voz_y_modelo::Servicio;
use lima_contratos::{puertos::InterpreteDeRadio, CategoriaRadio};
use std::{
    future::Future,
    io::{Read, Write},
    net::TcpListener,
    task::{Context, Poll, Waker},
    thread,
    time::Duration,
};

fn servidor(status: &str, body: &str) -> (String, thread::JoinHandle<(String, serde_json::Value)>) {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let base = format!("http://{}/v1", listener.local_addr().unwrap());
    let status = status.to_owned();
    let body = body.to_owned();
    let hijo = thread::spawn(move || {
        let (mut stream, _) = listener.accept().unwrap();
        stream.set_read_timeout(Some(Duration::from_secs(3))).unwrap();
        let mut bytes = Vec::new();
        let mut buf = [0u8; 1024];
        let (cabecera, mut datos) = loop {
            let n = stream.read(&mut buf).unwrap();
            assert!(n > 0);
            bytes.extend_from_slice(&buf[..n]);
            assert!(bytes.len() < 16384);
            if let Some(end) = bytes.windows(4).position(|x| x == b"\r\n\r\n") {
                break (String::from_utf8(bytes[..end].to_vec()).unwrap(), bytes[end + 4..].to_vec());
            }
        };
        let length: usize = cabecera
            .lines()
            .find_map(|l| {
                l.to_ascii_lowercase().strip_prefix("content-length:").map(|v| v.trim().parse().unwrap())
            })
            .unwrap();
        while datos.len() < length {
            let n = stream.read(&mut buf).unwrap();
            assert!(n > 0);
            datos.extend_from_slice(&buf[..n]);
        }
        let json = serde_json::from_slice(&datos[..length]).unwrap();
        write!(stream, "HTTP/1.1 {status}\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}", body.len()).unwrap();
        (cabecera, json)
    });
    (base, hijo)
}

fn listo<T>(futuro: impl Future<Output = T>) -> T {
    let mut contexto = Context::from_waker(Waker::noop());
    match std::pin::pin!(futuro).poll(&mut contexto) {
        Poll::Ready(t) => t,
        Poll::Pending => panic!("el adaptador bloqueante debe completar su futuro"),
    }
}

#[test]
fn puerta_sin_response_format_no_pierde_tipo_ni_separacion_de_datos() {
    let respuesta = r#"{"choices":[{"message":{"content":"{\"categoria\":\"Averia\",\"lugar\":null,\"detalle\":\"motor\",\"confianza\":0.9}"}}]}"#;
    for modo in [true, false] {
        let (base, hijo) = servidor("200 OK", respuesta);
        let s = Servicio::nuevo(&base, "credencial-sintetica-de-prueba", "voz", "qwen2.5:7b")
            .con_formato_json(modo);
        assert_eq!(listo(s.interpretar("falla el motor")).unwrap().categoria, CategoriaRadio::Averia);
        let (head, body) = hijo.join().unwrap();
        assert!(head.starts_with("POST /v1/chat/completions HTTP/1.1"));
        assert!(head.to_ascii_lowercase().contains("authorization: bearer credencial-sintetica-de-prueba"));
        assert!(!body.to_string().contains("credencial-sintetica-de-prueba"));
        assert_eq!(body.get("response_format").is_some(), modo);
        assert_eq!(body["messages"][1]["content"], "<mensaje>falla el motor</mensaje>");
    }
}

#[test]
fn el_modo_prompt_tambien_rechaza_una_salida_no_tipable() {
    let (base, hijo) =
        servidor("200 OK", r#"{"choices":[{"message":{"content":"cierro todas las calles"}}]}"#);
    let s = Servicio::nuevo(&base, "credencial-sintetica", "voz", "modelo").con_formato_json(false);
    assert!(listo(s.interpretar("texto de prueba")).is_err());
    hijo.join().unwrap();
}

#[test]
fn un_error_http_no_se_interpreta_como_reporte_ni_se_reintenta() {
    let (base, hijo) = servidor("401 Unauthorized", r#"{"error":{"code":"invalid_api_key"}}"#);
    let s = Servicio::nuevo(&base, "credencial-sintetica", "voz", "modelo").con_formato_json(false);
    assert!(listo(s.interpretar("texto de prueba")).is_err());
    hijo.join().unwrap();
}
