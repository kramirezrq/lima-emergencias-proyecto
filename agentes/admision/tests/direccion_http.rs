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
                assert!(inicio.elapsed() < Duration::from_secs(10), "cliente no realizó el reintento");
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
fn ejecutar(respuestas: Vec<String>) -> (Result<(), RechazoExtraccion>, Vec<Value>, Vec<Evento>, Admision) {
    let (base, hilo) = servidor(respuestas);
    let modelo = ExtractorHttp::nuevo(&base, "clave-sintetica", "modelo-local").unwrap();
    let (m, d) = (mapa(), doctrina());
    let c = catalogo(&m);
    let e = ExtractoresHttp { principal: &modelo, alternativa: &modelo, catalogo: &c };
    let ctx = Contexto { mapa: &m, doctrina: &d, ahora_s: 0.0 };
    let mut a = Admision::default();
    let r = esperar(a.recibir_texto_http_localizado(
        &llamada(),
        "Incendio en Avenida Primavera, cuadra dos, Surco; dos heridos",
        &e,
        &ctx,
    ));
    let eventos = a.al_tick(&ctx);
    (r, hilo.join().unwrap(), eventos, a)
}
#[test]
fn nominal_direccion_separada_llega_al_bus_con_nodo_del_catalogo() {
    let (r, req, eventos, _) = ejecutar(vec![respuesta().to_string()]);
    r.unwrap();
    assert!(matches!(&eventos[..],[Evento::IncidenteReportado{incidente}]if incidente.nodo==NodoId(2)));
    assert_eq!(req[0]["messages"].as_array().unwrap().len(), 2);
    assert_eq!(
        req[0]["messages"][1]["content"],
        "Incendio en Avenida Primavera, cuadra dos, Surco; dos heridos"
    );
    assert_eq!(
        req[0]["response_format"]["json_schema"]["schema"],
        serde_json::from_str::<Value>(ESQUEMA_DIRECCION).unwrap()
    );
}
#[test]
fn esquema_y_catalogo_retroalimentan_dos_reintentos_sin_cambiar_texto() {
    let mut otro = respuesta();
    otro["via"] = json!("Avenida Desconocida");
    let (r, req, eventos, _) = ejecutar(vec!["{}".into(), otro.to_string(), respuesta().to_string()]);
    r.expect("REINTENTOS_COMPATIBLES_CON_PROVEEDOR");
    assert_eq!(req.len(), 3);
    assert_eq!(eventos.len(), 1);
    assert!(req[1]["messages"][0]["content"].as_str().unwrap().contains("campos distintos"));
    assert!(req[2]["messages"][0]["content"].as_str().unwrap().contains("catálogo rechazó"));
    assert!(req[2]["messages"][0]["content"].as_str().unwrap().contains("Desconocida"));
    for r in req {
        assert_eq!(
            r["messages"].as_array().unwrap().last().unwrap()["content"],
            "Incendio en Avenida Primavera, cuadra dos, Surco; dos heridos"
        );
    }
}
#[test]
fn semantica_rechazada_vuelve_como_motivo_no_como_respuesta_corregida() {
    let mut mala = respuesta();
    mala["gravedad"] = json!(99);
    let (r, req, eventos, _) = ejecutar(vec![mala.to_string(), respuesta().to_string()]);
    r.unwrap();
    assert_eq!(eventos.len(), 1);
    assert!(req[1]["messages"][0]["content"].as_str().unwrap().contains("gravedad fuera"));
}
#[test]
fn tres_rechazos_no_emiten_incidente_y_no_consumen_id() {
    let mut mala = respuesta();
    mala["cuadra"] = json!(77);
    let (r, req, eventos, mut agente) = ejecutar(vec![mala.to_string(); 3]);
    let error = r.unwrap_err();
    assert_eq!(error.motivos.len(), 3);
    assert_eq!(req.len(), 3);
    assert!(!eventos.iter().any(|e| matches!(e, Evento::IncidenteReportado { .. })));
    let (base, h) = servidor(vec![respuesta().to_string()]);
    let modelo = ExtractorHttp::nuevo(&base, "clave-sintetica", "modelo-local").unwrap();
    let (m, d) = (mapa(), doctrina());
    let c = catalogo(&m);
    let e = ExtractoresHttp { principal: &modelo, alternativa: &modelo, catalogo: &c };
    let ctx = Contexto { mapa: &m, doctrina: &d, ahora_s: 0.0 };
    esperar(agente.recibir_texto_http_localizado(
        &llamada(),
        "Incendio en Avenida Primavera, cuadra dos, Surco",
        &e,
        &ctx,
    ))
    .unwrap();
    assert!(agente.al_tick(&ctx).iter().any(|e| matches!(e, Evento::IncidenteReportado { .. })));
    h.join().unwrap();
}
#[test]
fn distrito_ajeno_y_cuadra_ausente_no_se_reparan_con_el_catalogo() {
    let mut ajeno = respuesta();
    ajeno["distrito"] = json!("Miraflores");
    let mut ausente = respuesta();
    ausente["cuadra"] = Value::Null;
    let (r, _, eventos, _) = ejecutar(vec![ajeno.to_string(), ausente.to_string(), ausente.to_string()]);
    let e = r.unwrap_err();
    assert!(e.motivos[0].contains("distrito extraído"));
    assert!(e.motivos[1].contains("cuadra ausente"));
    assert!(!eventos.iter().any(|e| matches!(e, Evento::IncidenteReportado { .. })));
}
#[test]
fn nodo_inventado_y_campos_sobrantes_son_rechazados() {
    let mut v = respuesta();
    v["nodo"] = json!(2);
    assert!(interpretar_direccion(&v.to_string()).is_err());
    let mut v = respuesta();
    v["extra"] = json!(1);
    assert!(interpretar_direccion(&v.to_string()).is_err());
}
#[test]
fn abstencion_no_se_convierte_en_emergencia_del_contrato() {
    let mut v = respuesta();
    v["tipo"] = Value::Null;
    assert!(interpretar_direccion(&v.to_string()).err().unwrap().contains("no se identifica una emergencia"));
}

#[test]
fn salida_nula_valida_es_abstencion_sin_borrador_y_malformada_no_lo_es() {
    let mut v = respuesta();
    v["tipo"] = Value::Null;
    assert!(matches!(interpretar_salida(&v.to_string()), Ok(SalidaExtractor::Abstencion { .. })));
    let contrato = json!({"tipo":null,"via":"Avenida Primavera","nodo":null,"gravedad":4,"nivel_emergencia":1,"heridos":2});
    assert!(agente_admision::extraccion::extraer_borrador(&contrato.to_string()).is_err());
    v["gravedad"] = json!(99);
    assert!(interpretar_salida(&v.to_string()).is_err());
}
