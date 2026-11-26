use lima_contratos::{Libres, Mensaje, Unidad};
use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};

/// Un escenario dorado: lo que entra, y lo que debe haber ocurrido al final.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Escenario {
    pub nombre: String,
    pub semilla: u64,
    pub tick_s: f64,
    pub duracion_s: f64,
    /// Agentes reales que hacen falta para cumplirlo. Con la lista vacía lo cumplen los falsos.
    #[serde(default)] pub requiere: Vec<String>,
    /// Clínicas falsas que el simulador registra: camas iniciales y a quién derivan.
    #[serde(default)] pub clinicas: Vec<ConfigClinica>,
    /// Fallas de la red de réplicas (E7) o del GPS de una unidad (E10). El simulador las ignora; las ejecuta el banco de pruebas de cada equipo.
    #[serde(default)] pub fallas: Vec<Falla>,
    pub unidades: Vec<Unidad>,
    pub entradas: Vec<Mensaje>,
    pub esperados: Vec<Esperado>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Falla {
    pub t: f64,
    /// `cae_lider`, `particion` o `fin_particion` (E7); `silencio_gps` (E10).
    pub tipo: String,
    #[serde(default)] pub grupos: Vec<Vec<u8>>,
    /// Solo `silencio_gps`: la unidad que deja de reportar su posición desde `t`...
    #[serde(default)] pub unidad: Option<String>,
    /// ...hasta este instante (sin valor, para siempre).
    #[serde(default)] pub hasta_s: Option<f64>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ConfigClinica {
    pub id: String,
    pub libres: Libres,
    #[serde(default)] pub derivar_a: Option<String>,
}

/// Condición sobre el registro: cuántos mensajes con ese evento (y opcionalmente ese incidente)
/// ocurren hasta `antes_de_s`. Sin límites basta uno; con solo `veces_max` el mínimo es 0, así que `veces_max: 0` exige que no ocurra.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Esperado {
    pub ev: String,
    #[serde(default)] pub incidente: Option<String>,
    #[serde(default)] pub antes_de_s: Option<f64>,
    #[serde(default)] pub veces_min: Option<u32>,
    #[serde(default)] pub veces_max: Option<u32>,
    /// Campos del evento que deben tener exactamente estos valores (el resto se ignora).
    #[serde(default)] pub campos: Map<String, Value>,
}

/// Devuelve la lista de esperados que no se cumplieron.
pub fn verificar(registro: &[Mensaje], esperados: &[Esperado]) -> Result<(), Vec<String>> {
    let fallas: Vec<String> = esperados.iter().filter_map(|e| falla(registro, e)).collect();
    if fallas.is_empty() { Ok(()) } else { Err(fallas) }
}

fn falla(registro: &[Mensaje], esperado: &Esperado) -> Option<String> {
    let veces = registro.iter().filter(|m| cumple(m, esperado)).count() as u32;
    let minimo = esperado.veces_min.unwrap_or(if esperado.veces_max.is_some() { 0 } else { 1 });
    let de_menos = veces < minimo;
    let de_mas = esperado.veces_max.is_some_and(|max| veces > max);
    if !de_menos && !de_mas { return None; }
    Some(format!(
        "{} {:?} antes de {:?} s: ocurrió {veces} veces, se esperaba entre {} y {:?} (campos {:?})",
        esperado.ev, esperado.incidente, esperado.antes_de_s, minimo, esperado.veces_max, esperado.campos
    ))
}

fn cumple(mensaje: &Mensaje, esperado: &Esperado) -> bool {
    if mensaje.evento.nombre() != esperado.ev { return false; }
    if let Some(limite) = esperado.antes_de_s {
        if mensaje.t > limite { return false; }
    }
    let valor = serde_json::to_value(&mensaje.evento).unwrap_or_default();
    if esperado.campos.iter().any(|(campo, esperado)| valor.get(campo) != Some(esperado)) { return false; }
    let Some(buscado) = &esperado.incidente else { return true };
    ["incidente", "id"].iter().any(|campo| valor.get(campo).and_then(|v| v.as_str()) == Some(buscado.as_str()))
}
