//! Integracion «ambulancia en tunel»: el aviso de E10 llega al Despachador y este propone otra unidad.
//! El Despachador real es de E5 y aun no existe: aqui se usa uno minimo, solo para esta prueba.
//! Lo que se acredita es el enlace entre ambos (el aviso sale, llega y sirve), no la logica de E5.
use agente_enlace_de_campo::EnlaceDeCampo;
use lima_adaptadores_canales_tokio::{ordenar_canonico, Configuracion, Ejecutor};
use lima_contratos::{Agente, AgenteId, Contexto, Doctrina, Evento, IncidenteId, MapaDeLima, Mensaje, UnidadId};
use lima_falsos::{InterpreteGrabado, UnidadFalsa};
use lima_simulador::{verificar, Escenario, Simulador};
use std::sync::Arc;

/// Mapa de ejemplo del curso.
const MAPA: &str = include_str!("../../../datos/mapa_ejemplo.json");
/// Doctrina del curso: umbrales de silencio, espera, reintentos y confianza.
const DOCTRINA: &str = include_str!("../../../datos/doctrina.json");
/// Escenario del profesor: una ambulancia queda sin GPS dentro de un tunel.
const TUNEL: &str = include_str!("../../../escenarios/ambulancia_sin_senal_en_tunel.json");

/// Despachador minimo: asigna la primera unidad libre y, si esa unidad queda sin senal, asigna la siguiente.
struct DespachadorDePrueba {
    libres: Vec<UnidadId>,
    en_curso: Vec<(UnidadId, IncidenteId)>,
    escucha_sin_senal: bool,
}

// Construccion y la unica accion que sabe hacer: asignar.
impl DespachadorDePrueba {
    /// Crea un Despachador minimo para las pruebas de integracion.
    fn nuevo(e: &Escenario, escucha_sin_senal: bool) -> Self {
        Self { libres: e.unidades.iter().map(|u| u.id.clone()).collect(), en_curso: Vec::new(), escucha_sin_senal }
    }

    /// Toma la primera unidad libre, la anota a cargo del incidente y publica UnidadAsignada.
    fn asignar(&mut self, incidente: IncidenteId) -> Vec<Evento> {
        if self.libres.is_empty() { return Vec::new(); }
        let unidad = self.libres.remove(0);
        self.en_curso.push((unidad.clone(), incidente.clone()));
        vec![Evento::UnidadAsignada { unidad, incidente, plan_id: None, destino: None, tipo_ambulancia: None }]
    }
}

// El mismo contrato que cumple cualquier agente del sistema.
impl Agente for DespachadorDePrueba {
    /// Nombre con el que firma lo que publica.
    fn id(&self) -> AgenteId { AgenteId::nuevo("despachador-de-prueba") }

    /// Escucha los incidentes y, si se le pide, el aviso de unidad sin senal.
    fn escucha(&self, evento: &Evento) -> bool {
        matches!(evento, Evento::IncidenteReportado { .. })
            || (self.escucha_sin_senal && matches!(evento, Evento::UnidadSinSenal { .. }))
    }

    /// Ante un incidente asigna una unidad; ante una unidad sin senal, reasigna su incidente a otra.
    fn manejar(&mut self, entrada: &Mensaje, _ctx: &Contexto) -> Vec<Evento> {
        match &entrada.evento {
            Evento::IncidenteReportado { incidente } => self.asignar(incidente.id.clone()),
            Evento::UnidadSinSenal { unidad, .. } => {
                // Solo reacciona si la unidad callada tenia un incidente a cargo.
                match self.en_curso.iter().position(|(u, _)| u == unidad) {
                    Some(i) => { let (_, incidente) = self.en_curso.remove(i); self.asignar(incidente) }
                    None => Vec::new(),
                }
            }
            _ => Vec::new(),
        }
    }
}

/// Carga el escenario de la ambulancia en tunel desde los datos del proyecto.
fn escenario() -> Escenario {
    serde_json::from_str(TUNEL).expect("escenario valido")
}

/// E10 real con el modelo grabado, las unidades de prueba del escenario y el Despachador de prueba.
fn agentes(e: &Escenario, escucha_sin_senal: bool) -> Vec<Box<dyn Agente + Send>> {
    let grabado = InterpreteGrabado::desde_json(include_str!("../../../datos/radio_grabada.json")).expect("radio grabada valida");
    let mut lista: Vec<Box<dyn Agente + Send>> = vec![
        Box::new(EnlaceDeCampo::con_interprete(grabado)),
        Box::new(DespachadorDePrueba::nuevo(e, escucha_sin_senal)),
    ];
    for u in &e.unidades {
        let silencio = e.fallas.iter().find(|f| f.tipo == "silencio_gps" && f.unidad.as_deref() == Some(u.id.0.as_str()));
        let unidad = UnidadFalsa::nueva(&u.id.0, u.nodo.0);
        lista.push(Box::new(match silencio {
            Some(f) => unidad.calla_entre(f.t, f.hasta_s.unwrap_or(f64::MAX)),
            None => unidad,
        }));
    }
    lista
}

/// Ejecuta un escenario con el Enlace y el Despachador de prueba usando el simulador.
fn con_simulador(e: &Escenario, escucha_sin_senal: bool) -> Vec<Mensaje> {
    let mapa = MapaDeLima::desde_json(MAPA).expect("mapa");
    let doctrina = Doctrina::desde_json(DOCTRINA).expect("doctrina");
    let mut sim = Simulador::nuevo(&mapa, &doctrina, e.tick_s, e.duracion_s);
    for agente in agentes(e, escucha_sin_senal) {
        sim.registrar(agente);
    }
    e.entradas.iter().cloned().for_each(|m| sim.inyectar(m));
    sim.ejecutar().expect("simulacion")
}

/// Ejecuta un escenario con el Enlace y el Despachador de prueba usando tokio.
async fn con_tokio(e: &Escenario) -> Vec<Mensaje> {
    let mapa = Arc::new(MapaDeLima::desde_json(MAPA).expect("mapa"));
    let doctrina = Arc::new(Doctrina::desde_json(DOCTRINA).expect("doctrina"));
    let mut ejecutor = Ejecutor::nuevo(mapa, doctrina, Configuracion::nueva(e.tick_s, e.duracion_s));
    for agente in agentes(e, true) {
        ejecutor.registrar(agente);
    }
    e.entradas.iter().cloned().for_each(|m| ejecutor.inyectar(m));
    ejecutor.ejecutar().await.expect("ejecucion")
}

// Extrae de un registro todos los eventos UnidadAsignada con su tiempo y nombre de unidad.
fn asignadas(registro: &[Mensaje]) -> Vec<(f64, String)> {
    registro.iter().filter_map(|m| match &m.evento {
        Evento::UnidadAsignada { unidad, .. } => Some((m.t, unidad.0.clone())),
        _ => None,
    }).collect()
}

/// Se cumplen los cuatro esperados del escenario y AMB-02 se asigna en el instante del aviso.
#[test]
fn el_escenario_del_tunel_se_cumple_completo() {
    let e = escenario();
    let registro = con_simulador(&e, true);
    // Los cuatro esperados del escenario del profesor, sin filtrar: los de E10 y los del Despachador.
    verificar(&registro, &e.esperados).unwrap_or_else(|f| panic!("{f:?}"));
    // La segunda asignacion sale por el aviso de E10: en el mismo instante que UnidadSinSenal, no antes.
    let aviso = registro.iter().find(|m| m.evento.nombre() == "UnidadSinSenal").expect("aviso").t;
    assert_eq!(asignadas(&registro), vec![(10.0, "AMB-01".to_string()), (aviso, "AMB-02".to_string())]);
}

/// Control: sin escuchar el aviso solo se asigna AMB-01 y falta un esperado del escenario.
#[test]
fn sin_el_aviso_de_e10_nadie_propone_otra_unidad() {
    // Control: el mismo Despachador sin escuchar UnidadSinSenal no reasigna y el escenario falla.
    let e = escenario();
    let registro = con_simulador(&e, false);
    assert_eq!(asignadas(&registro), vec![(10.0, "AMB-01".to_string())]);
    let fallas = verificar(&registro, &e.esperados).expect_err("debe faltar la segunda asignacion");
    assert_eq!(fallas.len(), 1, "{fallas:?}");
}

/// El escenario completo da los mismos eventos en el simulador y en el ejecutor concurrente.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn el_tunel_completo_da_lo_mismo_en_tokio() {
    let e = escenario();
    let esperado = ordenar_canonico(con_simulador(&e, true)).expect("orden");
    let obtenido = ordenar_canonico(con_tokio(&e).await).expect("orden");
    assert_eq!(esperado, obtenido);
    verificar(&obtenido, &e.esperados).unwrap_or_else(|f| panic!("{f:?}"));
}
