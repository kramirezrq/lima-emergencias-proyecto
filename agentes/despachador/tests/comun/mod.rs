#![allow(dead_code)]
use agente_despachador::Despachador;
use lima_contratos::*;
pub struct Mundo {
    pub mapa: MapaDeLima,
    pub doctrina: Doctrina,
}
impl Mundo {
    pub fn nuevo() -> Self {
        Self {
            mapa: MapaDeLima::desde_json(include_str!("../../../../datos/mapa_ejemplo.json"))
                .unwrap(),
            doctrina: Doctrina::desde_json(include_str!("../../../../datos/doctrina.json"))
                .unwrap(),
        }
    }
    pub fn ctx(&self) -> Contexto<'_> {
        Contexto {
            ahora_s: 10.0,
            mapa: &self.mapa,
            doctrina: &self.doctrina,
        }
    }
}
pub fn unidad(id: &str, tipo: TipoUnidad) -> Unidad {
    Unidad {
        id: UnidadId::nuevo(id),
        tipo,
        nodo: NodoId(1),
        distrito: "Surco".into(),
        tipo_ambulancia: if tipo == TipoUnidad::Ambulancia {
            Some(TipoAmbulancia::III)
        } else {
            None
        },
    }
}
pub fn flota(tipo: TipoUnidad, n: u32) -> Vec<Unidad> {
    (0..n).map(|i| unidad(&format!("U-{i:03}"), tipo)).collect()
}
pub fn incidente(id: &str, tipo: Tipo) -> Incidente {
    Incidente {
        id: IncidenteId::nuevo(id),
        tipo,
        nodo: NodoId(1),
        distrito: "Surco".into(),
        gravedad: 3,
        nivel_emergencia: 1,
        codigo_incendio: None,
        triaje: None,
        heridos: 0,
        demanda: Demanda::new(),
    }
}
pub fn entrada(i: Incidente) -> Evento {
    Evento::IncidenteReportado { incidente: i }
}
pub fn enviar(a: &mut Despachador, e: Evento, m: &Mundo) -> Vec<Evento> {
    a.manejar(
        &Mensaje {
            t: 10.0,
            origen: "prueba".into(),
            evento: e,
        },
        &m.ctx(),
    )
}
pub fn plan(es: &[Evento]) -> Plan {
    es.iter()
        .rev()
        .find_map(|e| match e {
            Evento::PlanPropuesto { plan } => Some(plan.clone()),
            _ => None,
        })
        .expect("debe proponer un plan")
}
pub fn asignadas(es: &[Evento]) -> usize {
    es.iter()
        .filter(|e| matches!(e, Evento::UnidadAsignada { .. }))
        .count()
}
