mod comun;
use agente_serenazgo::{Serenazgo, Territorio};
use lima_contratos::{Agente, Evento, MapaDeLima, NodoId, TipoUnidad, Unidad};
use lima_simulador::{verificar, Escenario, Simulador};

#[test]
fn conserva_las_cinco_suscripciones_del_profesor() {
    let agente = Serenazgo::default();
    for json in [
        r#"{"ev":"UnidadAsignada","unidad":"U-1","incidente":"INC-1"}"#,
        r#"{"ev":"IncidenteReportado","id":"INC-1","tipo":"robo","nodo":1,"distrito":"Surco","gravedad":3,"nivel_emergencia":1}"#,
        r#"{"ev":"CalleCerrada","arista":1,"motivo":"x","emisor":"MML","latencia_s":1.0,"confiabilidad":0.9}"#,
        r#"{"ev":"CalleReabierta","arista":1}"#,
        r#"{"ev":"CruceAcordado","unidad":"U-1","de":"Surco","a":"San Borja","incidente":"INC-1","termino":1}"#,
    ] {
        let evento: Evento = serde_json::from_str(json).expect("ejemplo del contrato");
        assert!(agente.escucha(&evento));
    }
    assert!(!agente.escucha(&Evento::LlamadaDescartada { motivo: "prueba".into() }));
}

#[test]
fn escenario_rina_del_profesor_cierra_en_simulador_real() {
    let mapa = MapaDeLima::desde_json(include_str!("../../../datos/mapa_ejemplo.json")).unwrap();
    let doctrina = comun::doctrina();
    let escenario: Escenario =
        serde_json::from_str(include_str!("../../../escenarios/rina_notifica_pnp.json")).unwrap();
    // Frontera declarada sólo para este escenario sintético, no inferida del mapa real.
    let territorio = Territorio::nuevo("Surco", [0, 1, 2, 3, 4, 5, 6, 8, 9, 10].map(NodoId)).unwrap();
    let unidad =
        Unidad { distrito: "Surco".into(), tipo: TipoUnidad::Serenazgo, ..comun::unidad("SER-01", 0) };
    let mut sim = Simulador::nuevo(&mapa, &doctrina, 1.0, 65.0);
    sim.registrar(Box::new(Serenazgo::con_flota(territorio, vec![unidad])));
    for entrada in &escenario.entradas {
        sim.inyectar(entrada.clone());
    }
    let registro = sim.ejecutar().unwrap();
    assert!(verificar(&registro, &escenario.esperados).is_ok());
}
