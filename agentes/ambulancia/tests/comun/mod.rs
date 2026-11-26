//! Ayudas compartidas por las pruebas de la ambulancia.
#![allow(dead_code)]
use agente_ambulancia::Ambulancia;
use lima_contratos::*;

pub fn mundo() -> (MapaDeLima, Doctrina) {
    let mapa = MapaDeLima::desde_json(include_str!("../../../../datos/mapa_ejemplo.json")).unwrap();
    let doctrina = Doctrina::desde_json(include_str!("../../../../datos/doctrina.json")).unwrap();
    (mapa, doctrina)
}

pub fn contexto<'a>(mapa: &'a MapaDeLima, doctrina: &'a Doctrina) -> Contexto<'a> {
    Contexto {
        ahora_s: 0.0,
        mapa,
        doctrina,
    }
}

pub fn evento(texto: &str) -> Evento {
    serde_json::from_str(texto).unwrap()
}

pub fn enviar(a: &mut Ambulancia, e: Evento, ctx: &Contexto) {
    a.manejar(
        &Mensaje {
            t: ctx.ahora_s,
            origen: "prueba".into(),
            evento: e,
        },
        ctx,
    );
}

pub fn incidente(nodo: u32) -> Evento {
    evento(&format!(
        r#"{{"ev":"IncidenteReportado","id":"I","tipo":"medico","nodo":{nodo},"distrito":"Surco","gravedad":5,"nivel_emergencia":1}}"#
    ))
}

pub fn asignacion(extra: &str) -> Evento {
    evento(&format!(
        r#"{{"ev":"UnidadAsignada","unidad":"AMB-01","incidente":"I"{extra}}}"#
    ))
}

pub fn cama(incidente: &str) -> Evento {
    Evento::CamaReservada {
        clinica: ClinicaId::nuevo("CLI-03"),
        cama: CamaId::nuevo("UCI-1"),
        incidente: IncidenteId::nuevo(incidente),
    }
}

/// Avanza el reloj de 5 en 5 s y devuelve lo que publica la ambulancia en cada tick.
pub fn correr(a: &mut Ambulancia, ctx: &mut Contexto, ticks: u32) -> Vec<Evento> {
    let mut salidas = Vec::new();
    for tick in 0..=ticks {
        ctx.ahora_s = tick as f64 * 5.0;
        salidas.extend(a.al_tick(ctx));
    }
    salidas
}

pub fn llego_a(salidas: &[Evento], destino: NodoId) -> bool {
    salidas.iter().any(|e| {
        matches!(e, Evento::UnidadEn { nodo, restante_m, .. } if *nodo == destino && *restante_m == 0.0)
    })
}
