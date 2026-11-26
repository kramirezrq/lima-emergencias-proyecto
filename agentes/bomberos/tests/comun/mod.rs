#![allow(dead_code)]
use agente_bomberos::Bomberos;
use lima_contratos::*;

pub fn mapa() -> MapaDeLima {
    MapaDeLima::desde_json(include_str!("../../../../datos/mapa_ejemplo.json")).unwrap()
}
pub fn doctrina() -> Doctrina {
    Doctrina::desde_json(include_str!("../../../../datos/doctrina.json")).unwrap()
}
pub fn unidades(n: u32) -> Vec<Unidad> {
    (0..n)
        .map(|id| Unidad {
            id: UnidadId::nuevo(&format!("BOM-{id:03}")),
            tipo: TipoUnidad::Bomberos,
            nodo: NodoId(0),
            distrito: "Surco".into(),
            tipo_ambulancia: None,
        })
        .collect()
}
pub fn incendio(id: &str, codigo: u8) -> Incidente {
    Incidente {
        id: IncidenteId::nuevo(id),
        tipo: Tipo::Incendio,
        nodo: NodoId(2),
        distrito: "Surco".into(),
        gravedad: 3,
        nivel_emergencia: 1,
        codigo_incendio: Some(codigo),
        triaje: None,
        heridos: 0,
        demanda: Demanda::new(),
    }
}
pub fn agentes(n: u32) -> Vec<Bomberos> {
    Bomberos::flota_disponible(unidades(n), vec![incendio("INC-1", 2), incendio("INC-2", 1)]).unwrap()
}
pub fn orden(t: f64, unidad: &str, incidente: &str) -> Mensaje {
    Mensaje {
        t,
        origen: "despacho".into(),
        evento: Evento::UnidadAsignada {
            unidad: UnidadId::nuevo(unidad),
            incidente: IncidenteId::nuevo(incidente),
            plan_id: Some(PlanId(1)),
            destino: None,
            tipo_ambulancia: None,
        },
    }
}
pub fn enviar(agentes: &mut [Bomberos], mensaje: &Mensaje, ctx: &Contexto) -> Vec<Evento> {
    agentes.iter_mut().flat_map(|a| a.manejar(mensaje, ctx)).collect()
}
pub fn tick(agentes: &mut [Bomberos], ctx: &Contexto) -> Vec<Evento> {
    agentes.iter_mut().flat_map(|a| a.al_tick(ctx)).collect()
}
