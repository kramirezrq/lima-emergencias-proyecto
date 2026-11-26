use crate::{composicion, Catalogo, ErrorDeAguila, FichaDeEscenario};
use lima_simulador::Escenario;
const ALERTAS: &str = include_str!("../fixtures/aguila_alertas_en_vivo.json");
const BOMBEROS: &str = include_str!("../fixtures/aguila_bomberos_supervisado.json");
const HUMANO: &str = include_str!("../fixtures/aguila_aprobacion_humana.json");

pub fn buscar_vivo(c: &Catalogo, nombre: &str) -> Result<Escenario, ErrorDeAguila> {
    let contenido = match nombre {
        "aguila_aprobacion_humana" => Some(HUMANO),
        "aguila_alertas_en_vivo" => Some(ALERTAS),
        "aguila_bomberos_supervisado" => Some(BOMBEROS),
        _ => None,
    };
    let e = if let Some(contenido) = contenido {
        serde_json::from_str(contenido)
            .map_err(|fuente| ErrorDeAguila::EscenarioInvalido { nombre: nombre.into(), fuente })?
    } else {
        c.buscar(nombre)?.clone()
    };
    composicion::comprobar(&e)?;
    Ok(e)
}

pub fn fichas_vivas(c: &Catalogo) -> Vec<FichaDeEscenario> {
    let mut fichas = c.fichas();
    for f in &mut fichas {
        f.ejecutable = buscar_vivo(c, &f.nombre).is_ok();
    }
    fichas.insert(
        0,
        FichaDeEscenario {
            nombre: "aguila_aprobacion_humana".into(),
            requiere: vec!["despachador".into(), "comandante".into(), "ambulancia".into(), "clinicas".into()],
            ejecutable: true,
            duracion_s: 240.0,
            incidentes: 1,
            unidades: 3,
        },
    );
    fichas.push(FichaDeEscenario {
        nombre: "aguila_alertas_en_vivo".into(),
        requiere: vec![
            "infraestructura".into(),
            "enlace-de-campo".into(),
            "ambulancia".into(),
            "despachador".into(),
            "comandante".into(),
            "clinicas".into(),
        ],
        ejecutable: true,
        duracion_s: 240.0,
        incidentes: 1,
        unidades: 3,
    });
    fichas.push(FichaDeEscenario {
        nombre: "aguila_bomberos_supervisado".into(),
        requiere: vec!["despachador".into(), "comandante".into(), "bomberos".into()],
        ejecutable: true,
        duracion_s: 600.0,
        incidentes: 1,
        unidades: 3,
    });
    fichas
}
