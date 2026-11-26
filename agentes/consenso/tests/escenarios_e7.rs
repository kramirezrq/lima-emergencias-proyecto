//! Banco de pruebas de E7 sobre los escenarios dorados del profesor.
//! Mientras E5 (Despachador) no esté, sus `UnidadAsignada` se inyectan a mano con origen
//! `despachador-falso`. Las fallas de red del escenario las ejecuta el propio agente.
use agente_consenso::{Comando, Consenso, FallaDeRed, FallaProgramada};
use lima_contratos::{Agente, Doctrina, Evento, IncidenteId, MapaDeLima, Mensaje, UnidadId};
use lima_simulador::{verificar, Escenario, Falla, Simulador};
use std::path::PathBuf;

/// Busca primero en los escenarios propios de E7 (`agentes/consenso/escenarios`) y luego en los
/// del profesor (`escenarios/`). Los propios van aparte: la carpeta común debe tener exactamente
/// los 15 del profesor (lo comprueban `lima-simulador` y `lima-aguila-nucleo`).
fn cargar(nombre: &str) -> Escenario {
    let crate_dir = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    let propio = crate_dir.join(format!("escenarios/{nombre}.json"));

    let ruta = if propio.exists() {
        propio
    } else {
        crate_dir.join(format!("../../escenarios/{nombre}.json"))
    };

    serde_json::from_str(&std::fs::read_to_string(ruta).expect("escenario")).expect("json válido")
}

fn convertir(falla: &Falla) -> Option<FallaProgramada> {
    let falla_de_red = match falla.tipo.as_str() {
        "cae_lider" => FallaDeRed::CaeLider,
        "particion" => FallaDeRed::Particion(
            falla
                .grupos
                .iter()
                .map(|g| g.iter().map(|i| *i as usize).collect())
                .collect(),
        ),
        "fin_particion" => FallaDeRed::FinParticion,
        _ => return None,
    };
    Some(FallaProgramada {
        t_s: falla.t,
        falla: falla_de_red,
    })
}

/// Lo que haría E5: asignar `unidad` a `incidente` en el instante `t`.
fn asignacion_de_e5(t: f64, unidad: &str, incidente: &str) -> Mensaje {
    let evento = Evento::UnidadAsignada {
        unidad: UnidadId::nuevo(unidad),
        incidente: IncidenteId::nuevo(incidente),
        plan_id: None,
        destino: None,
        tipo_ambulancia: None,
    };
    Mensaje {
        t,
        origen: "despachador-falso".into(),
        evento,
    }
}

/// Corre el escenario y devuelve el registro y el log confirmado al final.
fn correr(escenario: &Escenario, extra: Vec<Mensaje>) -> (Vec<Mensaje>, Vec<Comando>) {
    let mapa =
        MapaDeLima::desde_json(include_str!("../../../datos/mapa_ejemplo.json")).expect("mapa");
    let doctrina =
        Doctrina::desde_json(include_str!("../../../datos/doctrina.json")).expect("doctrina");
    let fallas = escenario.fallas.iter().filter_map(convertir).collect();
    let consenso = Consenso::nuevo(5, escenario.semilla)
        .con_flota(escenario.unidades.clone())
        .con_fallas(fallas);
    // El simulador se queda con el agente; lo observamos desde fuera con un puntero compartido.
    let observado = std::rc::Rc::new(std::cell::RefCell::new(consenso));
    let mut sim = Simulador::nuevo(&mapa, &doctrina, escenario.tick_s, escenario.duracion_s);
    sim.registrar(Box::new(Compartido(observado.clone())));
    escenario
        .entradas
        .iter()
        .cloned()
        .chain(extra)
        .for_each(|m| sim.inyectar(m));
    let registro = sim.ejecutar().expect("simulación");
    let log = observado
        .borrow()
        .cluster()
        .log_confirmado()
        .into_iter()
        .map(|e| e.comando)
        .collect();
    (registro, log)
}

struct Compartido(std::rc::Rc<std::cell::RefCell<Consenso>>);

impl Agente for Compartido {
    fn id(&self) -> lima_contratos::AgenteId {
        self.0.borrow().id()
    }
    fn escucha(&self, evento: &Evento) -> bool {
        self.0.borrow().escucha(evento)
    }
    fn manejar(&mut self, entrada: &Mensaje, ctx: &lima_contratos::Contexto) -> Vec<Evento> {
        self.0.borrow_mut().manejar(entrada, ctx)
    }
    fn al_tick(&mut self, ctx: &lima_contratos::Contexto) -> Vec<Evento> {
        self.0.borrow_mut().al_tick(ctx)
    }
}

fn registrados(log: &[Comando]) -> Vec<String> {
    log.iter()
        .filter_map(|c| match c {
            Comando::RegistrarIncidente { incidente, .. } => Some(incidente.0.clone()),
            _ => None,
        })
        .collect()
}

#[test]
fn cruce_de_distrito_por_urgencia() {
    let escenario = cargar("cruce_de_distrito_por_urgencia");
    let (registro, _) = correr(&escenario, Vec::new());
    verificar(&registro, &escenario.esperados).unwrap_or_else(|f| panic!("{f:?}"));
}

#[test]
fn unidad_averiada_reasigna() {
    let escenario = cargar("unidad_averiada_reasigna");
    let (registro, _) = correr(
        &escenario,
        vec![asignacion_de_e5(15.0, "AMB-01", "INC-901")],
    );
    verificar(&registro, &escenario.esperados).unwrap_or_else(|f| panic!("{f:?}"));
}

#[test]
fn lider_cae_sin_perder_incidentes() {
    let escenario = cargar("lider_cae_sin_perder_incidentes");
    let e5 = vec![
        asignacion_de_e5(11.0, "AMB-01", "INC-1101"),
        asignacion_de_e5(21.0, "AMB-02", "INC-1102"),
        asignacion_de_e5(41.0, "AMB-03", "INC-1103"),
    ];
    let (registro, log) = correr(&escenario, e5);
    verificar(&registro, &escenario.esperados).unwrap_or_else(|f| panic!("{f:?}"));
    assert_eq!(
        registrados(&log),
        ["INC-1101", "INC-1102", "INC-1103"],
        "ningún incidente se pierde al caer el líder"
    );
}

#[test]
fn particion_3_2() {
    let escenario = cargar("particion_3_2");
    let e5 = vec![
        asignacion_de_e5(21.0, "AMB-01", "INC-1201"),
        asignacion_de_e5(51.0, "AMB-02", "INC-1202"),
    ];
    let (registro, log) = correr(&escenario, e5);
    verificar(&registro, &escenario.esperados).unwrap_or_else(|f| panic!("{f:?}"));
    assert_eq!(
        registrados(&log),
        ["INC-1201", "INC-1202"],
        "la mayoría (0, 1, 2) sigue confirmando durante la partición"
    );
}

#[test]
fn dos_averias_consecutivas() {
    let escenario = cargar("dos_averias_consecutivas");

    let e5 = vec![asignacion_de_e5(15.0, "AMB-01", "INC-1301")];

    let (registro, log) = correr(&escenario, e5);

    verificar(&registro, &escenario.esperados).unwrap_or_else(|fallas| panic!("{fallas:?}"));

    let reasignaciones = log
        .iter()
        .filter(|comando| matches!(comando, Comando::Reasignar { .. }))
        .count();

    assert_eq!(
        reasignaciones, 2,
        "Deben existir dos reasignaciones confirmadas"
    );
}

#[test]
fn caen_tres_de_cinco_replicas_no_confirma() {
    let escenario = cargar("caen_tres_de_cinco_replicas");

    let e5 = vec![
        asignacion_de_e5(20.0, "AMB-01", "INC-1401"),
        asignacion_de_e5(100.0, "AMB-02", "INC-1402"),
    ];

    let (_registro, log) = correr(&escenario, e5);

    let primera_confirmada = log.iter().any(|comando| {
        matches!(
            comando,
            Comando::Asignar { incidente, .. }
                if incidente.0 == "INC-1401"
        )
    });

    let segunda_confirmada = log.iter().any(|comando| {
        matches!(
            comando,
            Comando::Asignar { incidente, .. }
                if incidente.0 == "INC-1402"
        )
    });

    assert!(
        primera_confirmada,
        "La primera asignacion debio confirmarse con cinco replicas"
    );

    assert!(
        !segunda_confirmada,
        "No debe confirmarse la segunda asignacion con solo dos replicas activas"
    );
}
