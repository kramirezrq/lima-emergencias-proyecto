use lima_aguila_nucleo::{correr, Catalogo, Datos, ErrorDeAguila, Reproductor, Sesion, INCLUIDOS};
use lima_simulador::verificar;
use std::fs;
use std::path::PathBuf;

fn datos() -> Datos { Datos::incluidos().expect("datos del Hito 0") }

#[test]
fn los_incluidos_son_exactamente_la_carpeta_de_escenarios() {
    let carpeta = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../escenarios");
    let mut en_disco: Vec<String> = fs::read_dir(carpeta).expect("carpeta")
        .map(|e| e.expect("entrada").path())
        .filter(|p| p.extension().is_some_and(|x| x == "json"))
        .filter_map(|p| p.file_stem().and_then(|s| s.to_str()).map(String::from))
        .collect();
    en_disco.sort();
    let incluidos: Vec<String> = INCLUIDOS.iter().map(|(n, _)| n.to_string()).collect();
    assert_eq!(incluidos, en_disco, "agrega el escenario nuevo a INCLUIDOS en src/escenarios.rs");
}

#[test]
fn hay_quince_fichas_y_dos_ejecutables() {
    let fichas = Catalogo::incluido().unwrap().fichas();
    assert_eq!(fichas.len(), 15);
    let ejecutables: Vec<&str> = fichas.iter().filter(|f| f.ejecutable).map(|f| f.nombre.as_str()).collect();
    assert_eq!(ejecutables, ["destino_sin_camas_deriva", "incendio_con_heridos"]);
    let cola = fichas.iter().find(|f| f.nombre == "cola_mayor_que_flota").unwrap();
    assert_eq!(cola.incidentes, 12);
}

#[test]
fn un_escenario_que_requiere_agentes_no_se_carga() {
    let (catalogo, datos) = (Catalogo::incluido().unwrap(), datos());
    let error = Sesion::cargar(&catalogo, &datos, "plan_rechazado_repropone").err().unwrap();
    assert!(matches!(error, ErrorDeAguila::NoEjecutable { .. }), "{error}");
    let error = Sesion::cargar(&catalogo, &datos, "no_existe").err().unwrap();
    assert!(matches!(error, ErrorDeAguila::EscenarioDesconocido(_)));
}

#[test]
fn los_ejecutables_cumplen_sus_esperados() {
    let (catalogo, datos) = (Catalogo::incluido().unwrap(), datos());
    for ficha in catalogo.fichas().iter().filter(|f| f.ejecutable) {
        let escenario = catalogo.buscar(&ficha.nombre).unwrap();
        let registro = correr(escenario, &datos).unwrap();
        verificar(&registro, &escenario.esperados).unwrap_or_else(|f| panic!("{}: {f:?}", ficha.nombre));
    }
}

#[test]
fn la_reproduccion_entrega_el_registro_completo_y_en_orden() {
    let (catalogo, datos) = (Catalogo::incluido().unwrap(), datos());
    let escenario = catalogo.buscar("incendio_con_heridos").unwrap();
    let registro = correr(escenario, &datos).unwrap();
    for paso in [0.1, 0.7, 5.0, 1000.0] {
        let mut r = Reproductor::nuevo(registro.clone(), escenario.duracion_s);
        let mut entregados = r.avanzar(0.0);
        while !r.terminado() { entregados.extend(r.avanzar(paso)); }
        assert_eq!(entregados, registro, "paso {paso}");
        assert!(!r.reloj().corriendo);
        assert_eq!(r.reloj().t, escenario.duracion_s);
    }
}

#[test]
fn en_pausa_el_tic_no_avanza_y_la_velocidad_multiplica() {
    let mut r = Reproductor::nuevo(Vec::new(), 120.0);
    assert!(r.tic(1.0).is_empty());
    assert_eq!(r.reloj().t, 0.0);
    r.fijar_velocidad(30.0).unwrap();
    r.iniciar();
    r.tic(0.5);
    assert_eq!(r.reloj().t, 15.0);
    r.pausar();
    r.tic(0.5);
    assert_eq!(r.reloj().t, 15.0);
    assert!(r.fijar_velocidad(0.0).is_err());
    assert!(r.fijar_velocidad(f64::NAN).is_err());
    r.reiniciar();
    assert_eq!((r.reloj().t, r.reloj().velocidad), (0.0, 30.0));
}

#[test]
fn el_resumen_ubica_unidades_y_clinicas_en_el_mapa_del_escenario() {
    let (catalogo, datos) = (Catalogo::incluido().unwrap(), datos());
    let sesion = Sesion::cargar(&catalogo, &datos, "incendio_con_heridos").unwrap();
    let resumen = sesion.resumen(&datos.mapa_escenarios);
    assert_eq!(resumen.unidades.len(), 7);
    assert!(resumen.unidades.iter().all(|u| u.lon_lat.is_some()));
    let cli = &resumen.clinicas[0];
    assert_eq!((cli.id.as_str(), cli.derivar_a.as_deref()), ("CLI-03", Some("CLI-05")));
    assert_eq!(cli.lon_lat, Some([-76.98, -12.084]));
    assert_eq!(resumen.mensajes, sesion.reproductor.registro().len());
}
