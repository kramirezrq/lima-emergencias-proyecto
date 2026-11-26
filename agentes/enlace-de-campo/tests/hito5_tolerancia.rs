//! Hito 5: el agente sigue operando si cae la central y, si el propio agente se reinicia,
//! recupera su memoria: conserva el ultimo ping y las ordenes pendientes, y no repite lo confirmado.
use agente_enlace_de_campo::EnlaceDeCampo;
use lima_contratos::{Agente, Contexto, Doctrina, Evento, MapaDeLima, Mensaje, NodoId};

/// Crea una doctrina con la probabilidad de perdida de radio configurada.
fn doctrina(perdida_radio: f32) -> Doctrina {
    let mut d = Doctrina::desde_json(include_str!("../../../datos/doctrina.json")).expect("doctrina.json valida");
    d.enlace.perdida_radio = perdida_radio;
    d
}

/// Carga el mapa de prueba desde los datos del proyecto.
fn mapa() -> MapaDeLima {
    MapaDeLima::desde_json(include_str!("../../../datos/mapa_ejemplo.json")).expect("mapa valido")
}

/// Decodifica un mensaje JSON y lo entrega al agente con contexto actual.
fn entregar(agente: &mut EnlaceDeCampo, json: &str, doc: &Doctrina, mapa: &MapaDeLima) -> Vec<Evento> {
    let msg: Mensaje = serde_json::from_str(json).expect("evento valido");
    agente.manejar(&msg, &Contexto { ahora_s: msg.t, doctrina: doc, mapa })
}

/// Ejecuta ticks del agente en intervalos de 5 segundos y retorna los eventos con sus tiempos.
fn correr(agente: &mut EnlaceDeCampo, desde: u32, hasta: u32, doc: &Doctrina, mapa: &MapaDeLima) -> Vec<(u32, Evento)> {
    let mut salida = Vec::new();
    for t in (desde..=hasta).step_by(5) {
        let ctx = Contexto { ahora_s: f64::from(t), doctrina: doc, mapa };
        salida.extend(agente.al_tick(&ctx).into_iter().map(|e| (t, e)));
    }
    salida
}

/// Simula la caida y el regreso del agente: guarda su memoria y la carga en un agente nuevo.
fn reiniciar(agente: EnlaceDeCampo) -> EnlaceDeCampo {
    let memoria = agente.guardar().expect("memoria serializable");
    EnlaceDeCampo::default().restaurar(&memoria).expect("memoria valida")
}

/// Veinte ordenes con 60 % de perdida y dos unidades que reportan su posicion.
fn preparar(doc: &Doctrina, mapa: &MapaDeLima) -> EnlaceDeCampo {
    let mut agente = EnlaceDeCampo::default();
    for n in 1..=20 {
        let json = format!(r#"{{"ev":"UnidadAsignada","t":10.0,"unidad":"U-{n:02}","incidente":"INC-1"}}"#);
        entregar(&mut agente, &json, doc, mapa);
    }
    for unidad in ["U-01", "U-02"] {
        let json = format!(r#"{{"ev":"UnidadEn","t":10.0,"unidad":"{unidad}","nodo":6,"restante_m":0.0}}"#);
        entregar(&mut agente, &json, doc, mapa);
    }
    agente
}

/// Guardar, caer y recuperar a mitad del escenario da los mismos eventos que sin caida.
#[test]
fn una_caida_a_mitad_de_camino_no_cambia_el_resultado() {
    let (doc, mapa) = (doctrina(0.6), mapa());
    // Sin caida: la central no manda nada mas y el agente termina solo lo pendiente.
    let mut seguido = preparar(&doc, &mapa);
    let sin_caida = correr(&mut seguido, 10, 150, &doc, &mapa);
    assert!(sin_caida.iter().any(|(_, e)| matches!(e, Evento::OrdenSinRespuesta { .. })));
    assert!(sin_caida.iter().any(|(_, e)| matches!(e, Evento::UnidadSinSenal { .. })));

    // Con caida a los 25 s: hay ordenes a medio reintentar y relojes de silencio corriendo.
    let mut antes = preparar(&doc, &mapa);
    let mut con_caida = correr(&mut antes, 10, 25, &doc, &mapa);
    let mut despues = reiniciar(antes);
    con_caida.extend(correr(&mut despues, 30, 150, &doc, &mapa));

    assert_eq!(sin_caida, con_caida);
}

/// Tras recuperar la memoria se mantiene el ultimo reporte de posicion de cada unidad.
#[test]
fn conserva_el_ultimo_ping() {
    let (doc, mapa) = (doctrina(0.0), mapa());
    let mut agente = EnlaceDeCampo::default();
    entregar(&mut agente, r#"{"ev":"UnidadEn","t":100.0,"unidad":"AMB-02","nodo":7,"restante_m":0.0}"#, &doc, &mapa);
    let mut agente = reiniciar(agente);
    let salida = correr(&mut agente, 105, 140, &doc, &mapa);
    assert_eq!(salida.len(), 1, "{salida:?}");
    assert_eq!(salida[0].0, 135);
    assert!(matches!(
        &salida[0].1,
        Evento::UnidadSinSenal { ultimo_nodo: NodoId(7), silencio_s, .. } if *silencio_s == 35.0
    ));
}

/// Una orden confirmada antes de la caida no se vuelve a transmitir al volver.
#[test]
fn al_volver_no_repite_una_orden_ya_confirmada() {
    let (doc, mapa) = (doctrina(0.0), mapa());
    let asignada = r#"{"ev":"UnidadAsignada","t":10.0,"unidad":"AMB-02","incidente":"INC-017"}"#;
    let mut agente = EnlaceDeCampo::default();
    entregar(&mut agente, asignada, &doc, &mapa);
    assert_eq!(correr(&mut agente, 10, 30, &doc, &mapa).len(), 1, "se confirma una vez");

    // La central vuelve y reenvia la misma asignacion, con o sin reinicio del agente.
    let de_nuevo = r#"{"ev":"UnidadAsignada","t":60.0,"unidad":"AMB-02","incidente":"INC-017"}"#;
    entregar(&mut agente, de_nuevo, &doc, &mapa);
    assert!(correr(&mut agente, 60, 120, &doc, &mapa).is_empty());
    let mut agente = reiniciar(agente);
    entregar(&mut agente, de_nuevo, &doc, &mapa);
    assert!(correr(&mut agente, 60, 120, &doc, &mapa).is_empty());

    // Una orden distinta para la misma unidad si se transmite.
    let otra = r#"{"ev":"UnidadAsignada","t":130.0,"unidad":"AMB-02","incidente":"INC-018"}"#;
    entregar(&mut agente, otra, &doc, &mapa);
    assert_eq!(correr(&mut agente, 130, 150, &doc, &mapa).len(), 1);
}

/// Una memoria guardada que esta danada devuelve un error en vez de un agente a medias.
#[test]
fn una_memoria_danada_se_rechaza_sin_romper_nada() {
    assert!(EnlaceDeCampo::default().restaurar("esto no es una memoria").is_err());
}
