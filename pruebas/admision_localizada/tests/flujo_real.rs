use agente_admision::{Admision, CatalogoVias, Extractores, Llamada};
use agente_despachador::Despachador;
use lima_contratos::{puertos::ExtractorDeIncidente, *};
use lima_simulador::Simulador;
use std::{
    future::Future,
    sync::Arc,
    task::{Context, Poll, Wake, Waker},
};
struct Despertador(std::thread::Thread);
impl Wake for Despertador {
    fn wake(self: Arc<Self>) {
        self.0.unpark();
    }
}
fn esperar<F: Future>(f: F) -> F::Output {
    let w = Waker::from(Arc::new(Despertador(std::thread::current())));
    let mut ctx = Context::from_waker(&w);
    let mut f = std::pin::pin!(f);
    loop {
        match f.as_mut().poll(&mut ctx) {
            Poll::Ready(r) => return r,
            Poll::Pending => std::thread::park(),
        }
    }
}
struct Extraccion {
    via: &'static str,
    disponible: bool,
}
impl ExtractorDeIncidente for Extraccion {
    async fn extraer(&self, _: &str) -> Result<IncidenteBorrador, ErrorDeContrato> {
        if !self.disponible {
            return Err(ErrorDeContrato::Servicio("doble no disponible".into()));
        }
        Ok(IncidenteBorrador {
            tipo: Tipo::Incendio,
            via: self.via.into(),
            nodo: None,
            gravedad: 4,
            nivel_emergencia: 1,
            heridos: 0,
        })
    }
}
fn ejecutar(via: &'static str, falsa: bool) -> Vec<Mensaje> {
    let m = MapaDeLima::desde_json(include_str!("../../../datos/mapa_ejemplo.json")).unwrap();
    let d = Doctrina::desde_json(include_str!("../../../datos/doctrina.json")).unwrap();
    let c = CatalogoVias::desde_mapa(&m).unwrap();
    let p = Extraccion { via, disponible: false };
    let a = Extraccion { via, disponible: true };
    let e = Extractores { principal: &p, alternativa: &a, catalogo: &c };
    let mut admision = Admision::default();
    let l =
        Llamada { id: IncidenteId::nuevo("LLAMADA-E8"), distrito: "Surco".into(), falsa_confirmada: falsa };
    let r = esperar(admision.recibir_texto_localizado(
        &l,
        "llamada sintética de incendio",
        &e,
        &Contexto { mapa: &m, doctrina: &d, ahora_s: 0.0 },
    ));
    assert_eq!(r.is_ok(), falsa || via == "Av. Primavera 2");
    let flota = vec![Unidad {
        id: UnidadId::nuevo("BOM-1"),
        tipo: TipoUnidad::Bomberos,
        nodo: NodoId(0),
        distrito: "Surco".into(),
        tipo_ambulancia: None,
    }];
    let mut sim = Simulador::nuevo(&m, &d, 1.0, 5.0);
    sim.registrar(Box::new(admision));
    sim.registrar(Box::new(Despachador::nuevo(flota).unwrap()));
    sim.ejecutar().unwrap()
}
#[test]
fn texto_con_via_y_sin_nodo_cruza_e8_y_e5_reales_sin_fabricar_incidente_ni_aprobar() {
    let log = ejecutar("Av. Primavera 2", false);
    let incidentes: Vec<_> =
        log.iter().filter(|m| matches!(m.evento, Evento::IncidenteReportado { .. })).collect();
    assert_eq!(incidentes.len(), 1);
    assert_eq!(incidentes[0].origen, "admision");
    assert!(
        matches!(&incidentes[0].evento,Evento::IncidenteReportado{incidente}if incidente.nodo==NodoId(2)&&incidente.id.0=="LLAMADA-E8")
    );
    assert!(log
        .iter()
        .any(|m| m.origen == "despachador" && matches!(m.evento, Evento::PlanPropuesto { .. })));
    assert!(!log.iter().any(|m| matches!(
        m.evento,
        Evento::UnidadAsignada { .. } | Evento::PlanAprobado { .. } | Evento::UnidadEn { .. }
    )));
}
#[test]
fn falsa_y_via_inexistente_no_llegan_a_plan_aunque_haya_un_modelo_disponible() {
    for (via, falsa) in [("calle inventada", false), ("Av. Primavera 2", true)] {
        let log = ejecutar(via, falsa);
        assert_eq!(log.iter().filter(|m| matches!(m.evento, Evento::LlamadaDescartada { .. })).count(), 1);
        assert!(!log.iter().any(|m| matches!(
            m.evento,
            Evento::IncidenteReportado { .. } | Evento::PlanPropuesto { .. } | Evento::UnidadAsignada { .. }
        )));
    }
}
