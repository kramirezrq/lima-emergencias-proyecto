//! Hito 1: vigilancia de silencio de GPS de las unidades y deteccion de senales perdidas.
use agente_enlace_de_campo::EnlaceDeCampo;
use lima_contratos::{Agente, Contexto, Doctrina, Evento, MapaDeLima, Mensaje, NodoId, UnidadId};

/// Crea una doctrina con el umbral de silencio configurado en segundos.
fn doctrina_con_silencio(silencio_s: f64) -> Doctrina {
    let mut d = Doctrina::desde_json(include_str!("../../../datos/doctrina.json"))
        .expect("doctrina.json valida");
    d.enlace.silencio_max_s = silencio_s;
    d
}

/// Carga el mapa de prueba desde los datos del proyecto.
fn mapa() -> MapaDeLima {
    MapaDeLima::desde_json(include_str!("../../../datos/mapa_ejemplo.json"))
        .expect("mapa valido")
}

/// Construye un contexto de simulacion con la hora, doctrina y mapa dados.
fn contexto<'a>(t: f64, doctrina: &'a Doctrina, mapa: &'a MapaDeLima) -> Contexto<'a> {
    Contexto { ahora_s: t, doctrina, mapa }
}

/// Pasado el silencio maximo sale UnidadSinSenal, y no se repite en los ticks siguientes.
#[test]
fn unidad_publica_sin_senal_despues_del_umbral_una_sola_vez() {
    let doc = doctrina_con_silencio(30.0);
    let mapa = mapa();
    let mut agente = EnlaceDeCampo::default();

    let msg: Mensaje = serde_json::from_str(
        r#"{"ev":"UnidadEn","t":100.0,"unidad":"U-1","nodo":1,"restante_m":10.0}"#
    ).expect("evento valido");
    let eventos = agente.manejar(&msg, &contexto(100.0, &doc, &mapa));
    assert_eq!(eventos.len(), 0);

    let eventos = agente.al_tick(&contexto(135.0, &doc, &mapa));
    assert_eq!(eventos.len(), 1);
    assert!(matches!(
        &eventos[0],
        Evento::UnidadSinSenal { unidad, ultimo_nodo, .. }
        if unidad == &UnidadId::nuevo("U-1") && *ultimo_nodo == NodoId(1)
    ));

    let eventos = agente.al_tick(&contexto(145.0, &doc, &mapa));
    assert_eq!(eventos.len(), 0, "no debe repetir UnidadSinSenal");
}

/// Una unidad en silencio que vuelve a reportar posicion produce SenalRecuperada.
#[test]
fn unidad_sin_senal_genera_senal_recuperada_al_recibir_unidad_en() {
    let doc = doctrina_con_silencio(30.0);
    let mapa = mapa();
    let mut agente = EnlaceDeCampo::default();

    let msg: Mensaje = serde_json::from_str(
        r#"{"ev":"UnidadEn","t":100.0,"unidad":"U-1","nodo":1,"restante_m":10.0}"#
    ).expect("evento valido");
    agente.manejar(&msg, &contexto(100.0, &doc, &mapa));

    agente.al_tick(&contexto(135.0, &doc, &mapa));

    let msg: Mensaje = serde_json::from_str(
        r#"{"ev":"UnidadEn","t":140.0,"unidad":"U-1","nodo":2,"restante_m":5.0}"#
    ).expect("evento valido");
    let eventos = agente.manejar(&msg, &contexto(140.0, &doc, &mapa));
    assert_eq!(eventos.len(), 1);
    assert!(matches!(
        &eventos[0],
        Evento::SenalRecuperada { unidad, nodo }
        if unidad == &UnidadId::nuevo("U-1") && *nodo == NodoId(2)
    ));

    let eventos = agente.al_tick(&contexto(160.0, &doc, &mapa));
    assert_eq!(eventos.len(), 0, "reloj debe haberse reiniciado");
}

/// Una unidad averiada no produce UnidadSinSenal por mas que pase el tiempo.
#[test]
fn unidad_averiada_nunca_genera_sin_senal() {
    let doc = doctrina_con_silencio(30.0);
    let mapa = mapa();
    let mut agente = EnlaceDeCampo::default();

    let msg: Mensaje = serde_json::from_str(
        r#"{"ev":"UnidadEn","t":100.0,"unidad":"U-2","nodo":1,"restante_m":10.0}"#
    ).expect("evento valido");
    agente.manejar(&msg, &contexto(100.0, &doc, &mapa));

    let msg: Mensaje = serde_json::from_str(
        r#"{"ev":"UnidadAveriada","t":110.0,"unidad":"U-2","causa":"motor"}"#
    ).expect("evento valido");
    agente.manejar(&msg, &contexto(110.0, &doc, &mapa));

    let eventos = agente.al_tick(&contexto(145.0, &doc, &mapa));
    assert_eq!(eventos.len(), 0, "unidad averiada no genera sin_senal");
}

/// Un reporte de posicion no devuelve a la vigilancia a una unidad averiada.
#[test]
fn unidad_averiada_sigue_sin_vigilarse_aunque_llegue_un_ping() {
    let doc = doctrina_con_silencio(30.0);
    let mapa = mapa();
    let mut agente = EnlaceDeCampo::default();
    for json in [
        r#"{"ev":"UnidadAveriada","t":100.0,"unidad":"U-3","causa":"motor"}"#,
        r#"{"ev":"UnidadEn","t":105.0,"unidad":"U-3","nodo":1,"restante_m":0.0}"#,
    ] {
        let msg: Mensaje = serde_json::from_str(json).expect("evento valido");
        assert!(agente.manejar(&msg, &contexto(105.0, &doc, &mapa)).is_empty());
    }
    assert!(agente.al_tick(&contexto(200.0, &doc, &mapa)).is_empty());
}

/// Con dos unidades calladas en el mismo tick, los avisos salen siempre en el mismo orden.
#[test]
fn dos_unidades_en_silencio_salen_siempre_en_el_mismo_orden() {
    let doc = doctrina_con_silencio(30.0);
    let mapa = mapa();
    let mut agente = EnlaceDeCampo::default();
    for json in [
        r#"{"ev":"UnidadEn","t":100.0,"unidad":"U-9","nodo":1,"restante_m":0.0}"#,
        r#"{"ev":"UnidadEn","t":100.0,"unidad":"U-1","nodo":2,"restante_m":0.0}"#,
        r#"{"ev":"UnidadEn","t":100.0,"unidad":"U-5","nodo":1,"restante_m":0.0}"#,
    ] {
        let msg: Mensaje = serde_json::from_str(json).expect("evento valido");
        agente.manejar(&msg, &contexto(100.0, &doc, &mapa));
    }
    let orden: Vec<UnidadId> = agente
        .al_tick(&contexto(140.0, &doc, &mapa))
        .into_iter()
        .filter_map(|e| match e {
            Evento::UnidadSinSenal { unidad, .. } => Some(unidad),
            _ => None,
        })
        .collect();
    let esperado: Vec<UnidadId> = ["U-1", "U-5", "U-9"].into_iter().map(UnidadId::nuevo).collect();
    assert_eq!(orden, esperado);
}
