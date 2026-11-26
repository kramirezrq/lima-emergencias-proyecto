//! Controlador mínimo: sólo datos sintéticos. No hay autoaprobación ni lectura de micrófono.
mod comun;
use agente_admision::{modelo::ExtractorHttp, Admision, CatalogoVias, Extractores, Llamada};
use lima_contratos::*;
use std::io::{self, Read};
fn cliente(prefijo: &str) -> Result<ExtractorHttp, Box<dyn std::error::Error>> {
    Ok(ExtractorHttp::nuevo(
        &comun::variable(&format!("{prefijo}_BASE"))?,
        &comun::variable(&format!("{prefijo}_KEY"))?,
        &comun::variable(&format!("{prefijo}_NAME"))?,
    )?)
}
fn main() -> Result<(), Box<dyn std::error::Error>> {
    let args: Vec<_> = std::env::args().collect();
    if args.len() != 3 {
        return Err(comun::error("uso: llamada_texto ID DISTRITO; texto sintético por stdin; configurar ADMISION_MODEL_* y ADMISION_ALT_*"));
    }
    let mut texto = String::new();
    io::stdin().take(8193).read_to_string(&mut texto)?;
    if texto.trim().is_empty() || texto.len() > 8192 {
        return Err(comun::error("texto fuera de límite"));
    }
    let mapa = MapaDeLima::desde_json(include_str!("../../../datos/mapa_ejemplo.json"))?;
    let doctrina = Doctrina::desde_json(include_str!("../../../datos/doctrina.json"))?;
    let catalogo = CatalogoVias::desde_mapa(&mapa)?;
    let (p, a) = (cliente("ADMISION_MODEL")?, cliente("ADMISION_ALT")?);
    let servicios = Extractores { principal: &p, alternativa: &a, catalogo: &catalogo };
    let llamada =
        Llamada { id: IncidenteId::nuevo(&args[1]), distrito: args[2].clone(), falsa_confirmada: false };
    let ctx = Contexto { mapa: &mapa, doctrina: &doctrina, ahora_s: 0.0 };
    let mut admision = Admision::default();
    let resultado = comun::esperar(admision.recibir_texto_localizado(&llamada, &texto, &servicios, &ctx));
    for evento in admision.al_tick(&ctx) {
        println!("{}", serde_json::to_string(&Mensaje { t: 0.0, origen: "admision".into(), evento })?);
    }
    resultado.map_err(Into::into)
}
