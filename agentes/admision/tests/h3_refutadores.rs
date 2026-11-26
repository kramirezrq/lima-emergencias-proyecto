mod comun;
use agente_admision::{direccion_http::*, modelo::ExtractorHttp, Admision, CatalogoVias, DireccionConocida};
use comun::*;
use lima_contratos::*;
use serde_json::{json, Value};
use std::{
    io::{Read, Write},
    net::TcpListener,
    thread,
    time::Duration,
};

fn respuesta() -> Value {
    json!({"tipo":"incendio","via":"Avenida Primavera","cuadra":2,"distrito":"Surco",
        "nodo":null,"gravedad":4,"nivel_emergencia":1,"heridos":2})
}
fn servidor(respuestas: Vec<String>) -> (String, thread::JoinHandle<Vec<Value>>) {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    listener.set_nonblocking(true).unwrap();
    let base = format!("http://{}/v1", listener.local_addr().unwrap());
    let hilo = thread::spawn(move || {
        let mut recibidas = Vec::new();
        for contenido in respuestas {
            let inicio = std::time::Instant::now();
            let mut s = loop {
                if let Ok((s, _)) = listener.accept() {
                    break s;
                }
                if inicio.elapsed() >= Duration::from_secs(2) {
                    return recibidas;
                }
                thread::sleep(Duration::from_millis(2));
            };
            s.set_read_timeout(Some(Duration::from_secs(3))).unwrap();
            let mut buf = Vec::new();
            let (cab, largo) = loop {
                let mut b = [0; 4096];
                let n = s.read(&mut b).unwrap();
                assert!(n > 0);
                buf.extend_from_slice(&b[..n]);
                if let Some(cab) = buf.windows(4).position(|b| b == b"\r\n\r\n") {
                    let largo = String::from_utf8_lossy(&buf[..cab])
                        .lines()
                        .find_map(|l| {
                            l.to_ascii_lowercase()
                                .strip_prefix("content-length:")
                                .map(|x| x.trim().parse::<usize>().unwrap())
                        })
                        .unwrap();
                    break (cab + 4, largo);
                }
            };
            while buf.len() < cab + largo {
                let mut b = [0; 4096];
                let n = s.read(&mut b).unwrap();
                assert!(n > 0);
                buf.extend_from_slice(&b[..n]);
            }
            let peticion: Value = serde_json::from_slice(&buf[cab..cab + largo]).unwrap();
            let mensajes = peticion["messages"].as_array().unwrap();
            let protocolo =
                mensajes.len() == 2 && mensajes[0]["role"] == "system" && mensajes[1]["role"] == "user";
            recibidas.push(peticion);
            if !protocolo {
                let error = "System message must be at the beginning.";
                write!(
                    s,
                    "HTTP/1.1 400 Bad Request\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{}",
                    error.len(),
                    error
                )
                .unwrap();
                continue;
            }
            let cuerpo = json!({"choices":[{"message":{"content":contenido}}]}).to_string();
            write!(
                s,
                "HTTP/1.1 200 OK\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{}",
                cuerpo.len(),
                cuerpo
            )
            .unwrap();
        }
        recibidas
    });
    (base, hilo)
}
fn catalogo(m: &MapaDeLima) -> CatalogoVias {
    CatalogoVias::nuevo(
        m,
        vec![DireccionConocida {
            via: "Avenida Primavera cuadra 2".into(),
            distrito: "Surco".into(),
            nodo: NodoId(2),
        }],
    )
    .unwrap()
}
fn ejecutar(
    respuestas: Vec<String>,
    texto: &str,
) -> (Result<(), RechazoExtraccion>, Vec<Value>, Vec<Evento>, Admision) {
    let (base, hilo) = servidor(respuestas);
    let modelo = ExtractorHttp::nuevo(&base, "clave-sintetica", "modelo-local").unwrap();
    let (m, d) = (mapa(), doctrina());
    let c = catalogo(&m);
    let e = ExtractoresHttp { principal: &modelo, alternativa: &modelo, catalogo: &c };
    let ctx = Contexto { mapa: &m, doctrina: &d, ahora_s: 0.0 };
    let mut a = Admision::default();
    let r = esperar(a.recibir_texto_http_localizado(&llamada(), texto, &e, &ctx));
    let eventos = a.al_tick(&ctx);
    (r, hilo.join().unwrap(), eventos, a)
}

#[test]
fn control_nominal_direccion_confirmada_si_llega_a_incidente() {
    let (r, req, ev, _) =
        ejecutar(vec![respuesta().to_string()], "Incendio en Avenida Primavera cuadra dos en Surco");
    r.expect("CONTROL_POSITIVO_DIRECCION_CONOCIDA");
    assert_eq!(req.len(), 1);
    assert!(matches!(&ev[..],[Evento::IncidenteReportado{incidente}]if incidente.nodo==NodoId(2)));
}
#[test]
fn abstencion_descarta_deliberadamente_antes_de_geolocalizar() {
    let mut falso = respuesta();
    falso["tipo"] = Value::Null;
    falso["via"] = json!("Vía desconocida");
    falso["cuadra"] = json!(9999);
    let (r, req, ev, _) = ejecutar(vec![falso.to_string()], "No hay emergencia, esta llamada es una broma");
    assert!(r.is_ok(), "ABSTENCION_NO_ES_UN_FALLO_DE_CATALOGO: {r:?}");
    assert_eq!(req.len(), 1, "una abstención válida no agota tres intentos");
    assert!(
        matches!(&ev[..],[Evento::LlamadaDescartada{motivo}]if motivo.starts_with("abstención del extractor:"))
    );
}
#[test]
fn numero_dudoso_no_puede_admitirse_aunque_modelo_y_catalogo_coincidan() {
    let (r, _req, ev, _) = ejecutar(
        vec![respuesta().to_string(); 3],
        "Incendio en Avenida Primavera cuadra dos o tres en Surco",
    );
    assert!(r.is_err(), "CUADRA_DUDOSA_NO_DEBE_LLEGAR_A_INCIDENTE");
    assert!(!ev.iter().any(|e| matches!(e, Evento::IncidenteReportado { .. })));
    assert!(r.unwrap_err().motivos.iter().all(|m| m.contains("cuadra no inequívoca")));
}
