//! Laboratorio de audio sintético: usa ASR y extractor reales, sin micrófono ni autoaprobación.
mod comun;
use agente_admision::{
    direccion_http::ExtractoresHttp, modelo::ExtractorHttp, Admision, CatalogoVias, DireccionConocida,
    Llamada,
};
use lima_contratos::*;
use std::{fs, io::Read};

fn extractor() -> Result<ExtractorHttp, Box<dyn std::error::Error>> {
    Ok(ExtractorHttp::nuevo(
        &comun::variable("ADMISION_MODEL_BASE")?,
        &comun::variable("ADMISION_MODEL_KEY")?,
        &comun::variable("ADMISION_MODEL_NAME")?,
    )?)
}

fn catalogo(mapa: &MapaDeLima) -> Result<CatalogoVias, Box<dyn std::error::Error>> {
    let base = mapa.nodos.iter().find(|n| n.id == NodoId(2)).ok_or("falta nodo conocido")?;
    if base.nombre != "Av. Primavera 2" {
        return Err("la preimagen de ubicación cambió".into());
    }
    let vias = [
        "Av. Primavera 2",
        "Avenida Primavera 2",
        "Avenida Primavera cuadra dos",
        "Avenida Primavera cuadra 2",
        "Av. Primavera cuadra 2",
    ];
    let entradas = vias
        .iter()
        .map(|via| DireccionConocida { via: (*via).into(), distrito: "Surco".into(), nodo: base.id })
        .collect();
    Ok(CatalogoVias::nuevo(mapa, entradas)?)
}

fn argumentos() -> Result<Vec<String>, Box<dyn std::error::Error>> {
    let args: Vec<_> = std::env::args().collect();
    if args.len() != 4 || !matches!(args[3].as_str(), "confirmada_falsa" | "evaluar" | "texto_control") {
        return Err("uso: llamada_audio_local ID ARCHIVO evaluar|confirmada_falsa|texto_control".into());
    }
    Ok(args)
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let args = argumentos()?;
    let mapa = MapaDeLima::desde_json(include_str!("../../../datos/mapa_ejemplo.json"))?;
    let doctrina = Doctrina::desde_json(include_str!("../../../datos/doctrina.json"))?;
    let catalogo = catalogo(&mapa)?;
    let modelo = extractor()?;
    let servicios = ExtractoresHttp { principal: &modelo, alternativa: &modelo, catalogo: &catalogo };
    let llamada = Llamada {
        id: IncidenteId::nuevo(&args[1]),
        distrito: "Surco".into(),
        falsa_confirmada: args[3] == "confirmada_falsa",
    };
    let mut audio = Vec::new();
    fs::File::open(&args[2])?.take(2097153).read_to_end(&mut audio)?;
    let ctx = Contexto { mapa: &mapa, doctrina: &doctrina, ahora_s: 0.0 };
    let mut agente = Admision::default();
    if args[3] != "texto_control" {
        return Err("este CLI sólo mide transcripciones congeladas".into());
    }
    let resultado = comun::esperar(agente.recibir_texto_http_localizado(
        &llamada,
        std::str::from_utf8(&audio)?,
        &servicios,
        &ctx,
    ));
    for evento in agente.al_tick(&ctx) {
        println!("{}", serde_json::to_string(&Mensaje { t: 0.0, origen: "admision".into(), evento })?);
    }
    if let Err(error) = &resultado {
        eprintln!("{}", serde_json::json!({"rechazos":error.motivos}));
    }
    resultado.map_err(Into::into)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn alias_confirmado_conserva_el_nodo_del_mapa() {
        let mapa = MapaDeLima::desde_json(include_str!("../../../datos/mapa_ejemplo.json")).unwrap();
        let vias = catalogo(&mapa).unwrap();
        assert_eq!(vias.resolver("Avenida Primavera, cuadra dos", "Surco", None, &mapa).unwrap(), NodoId(2));
        assert!(vias.resolver("Avenida Primavera, cuadra dos", "Surco", Some(NodoId(5)), &mapa).is_err());
    }

    #[test]
    fn no_asigna_ubicacion_a_cuadra_omitida_o_via_ajena() {
        let mapa = MapaDeLima::desde_json(include_str!("../../../datos/mapa_ejemplo.json")).unwrap();
        let vias = catalogo(&mapa).unwrap();
        assert!(vias.resolver("Avenida Primavera", "Surco", None, &mapa).is_err());
        assert!(vias.resolver("Avenida Benavides cuadra cinco", "Surco", None, &mapa).is_err());
    }
}
