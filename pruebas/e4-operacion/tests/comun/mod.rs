#![allow(dead_code)]
use agente_cobertura::{Cobertura, Sector};
use agente_serenazgo::{Serenazgo, Territorio};
use lima_contratos::{
    mapa::{Arista, Nodo, Zona},
    *,
};
use std::sync::{
    atomic::{AtomicUsize, Ordering},
    Arc,
};
pub fn mapa() -> MapaDeLima {
    MapaDeLima {
        nodos: (0..5).map(|i| Nodo { id: NodoId(i), lat: 0.0, lon: 0.0, nombre: format!("N{i}") }).collect(),
        aristas: (0..4)
            .map(|i| Arista {
                id: AristaId(i),
                u: NodoId(i),
                v: NodoId(i + 1),
                largo_m: 10.0,
                vel_kmh: 36.0,
                abierta: true,
            })
            .collect(),
        zonas: vec![Zona { id: ZonaId(0), nodo: NodoId(4), distrito: "Surco".into() }],
        clinicas: vec![],
    }
}
pub fn doctrina() -> Doctrina {
    Doctrina::desde_json(include_str!("../../../../datos/doctrina.json")).unwrap()
}
pub fn unidad(id: &str, n: u32) -> Unidad {
    Unidad {
        id: UnidadId::nuevo(id),
        tipo: TipoUnidad::Serenazgo,
        nodo: NodoId(n),
        distrito: "Surco".into(),
        tipo_ambulancia: None,
    }
}
pub fn agentes(mapa: &MapaDeLima) -> Vec<Box<dyn Agente + Send>> {
    let flota = vec![unidad("SER-A", 0), unidad("SER-Z", 1)];
    vec![
        Box::new(agente_despachador::Despachador::nuevo(flota.clone()).unwrap()),
        Box::new(Serenazgo::con_flota(
            Territorio::nuevo("Surco", (0..5).map(NodoId)).unwrap(),
            flota.clone(),
        )),
        Box::new(
            Cobertura::configurada(
                mapa.clone(),
                flota,
                vec![Sector::nuevo("Surco", (0..5).map(NodoId)).unwrap()],
            )
            .unwrap(),
        ),
        Box::new(lima_simulador::ComandanteSimulado),
    ]
}
pub fn incidente(id: &str, nodo: u32, distrito: &str, nivel: u8) -> Incidente {
    Incidente {
        id: IncidenteId::nuevo(id),
        tipo: Tipo::Rina,
        nodo: NodoId(nodo),
        distrito: distrito.into(),
        gravedad: 2,
        nivel_emergencia: nivel,
        codigo_incendio: None,
        triaje: None,
        heridos: 0,
        demanda: Demanda::new(),
    }
}
pub fn mensaje(t: f64, evento: Evento) -> Mensaje {
    Mensaje { t, origen: "entrada".into(), evento }
}
pub fn entradas(cierre: bool) -> Vec<Mensaje> {
    let mut e = vec![mensaje(1.0, Evento::IncidenteReportado { incidente: incidente("I-1", 4, "Surco", 1) })];
    if cierre {
        e.insert(
            0,
            mensaje(
                0.0,
                Evento::CalleCerrada {
                    arista: AristaId(0),
                    motivo: "control".into(),
                    emisor: Emisor::Mml,
                    latencia_s: 0.0,
                    confiabilidad: 1.0,
                },
            ),
        );
    }
    e
}
pub struct Vigilar(pub Box<dyn Agente + Send>, pub Arc<AtomicUsize>);
impl Drop for Vigilar {
    fn drop(&mut self) {
        self.1.fetch_add(1, Ordering::SeqCst);
    }
}
impl Agente for Vigilar {
    fn id(&self) -> AgenteId {
        self.0.id()
    }
    fn escucha(&self, e: &Evento) -> bool {
        self.0.escucha(e)
    }
    fn manejar(&mut self, m: &Mensaje, c: &Contexto) -> Vec<Evento> {
        self.0.manejar(m, c)
    }
    fn al_tick(&mut self, c: &Contexto) -> Vec<Evento> {
        self.0.al_tick(c)
    }
}
