//! Fixtures JSON que lee la interfaz (Vitest). Si un contrato cambia, esta prueba falla y la de TS también.
//! Para regenerarlos: `ACTUALIZAR_FIXTURES=1 cargo test -p lima-aguila-nucleo --test fixtures`
//! (en PowerShell: `$env:ACTUALIZAR_FIXTURES=1; cargo test ...`).

use lima_aguila_nucleo::{correr, Catalogo, Datos};
use lima_contratos::*;
use serde_json::Value;
use std::path::PathBuf;

fn ruta(nombre: &str) -> PathBuf { PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("fixtures").join(nombre) }

/// Compara como JSON (no como texto) para que los finales de línea de Windows no importen.
fn comparar_o_actualizar(nombre: &str, valor: &Value) {
    let archivo = ruta(nombre);
    if std::env::var_os("ACTUALIZAR_FIXTURES").is_some() {
        let texto = serde_json::to_string_pretty(valor).unwrap() + "\n";
        std::fs::write(&archivo, texto).unwrap();
        return;
    }
    let guardado: Value = serde_json::from_str(&std::fs::read_to_string(&archivo).unwrap_or_default())
        .unwrap_or_else(|_| panic!("{} falta o no es JSON; regenera con ACTUALIZAR_FIXTURES=1", archivo.display()));
    assert_eq!(&guardado, valor, "{nombre} está desactualizado; regenera con ACTUALIZAR_FIXTURES=1");
}

/// Si se agrega una variante a `Evento`, este `match` deja de compilar: hay que agregar su muestra.
fn indice(e: &Evento) -> usize {
    match e {
        Evento::IncidenteReportado { .. } => 0, Evento::LlamadaDescartada { .. } => 1, Evento::OrdenCierre { .. } => 2,
        Evento::CalleCerrada { .. } => 3, Evento::CalleReabierta { .. } => 4, Evento::UnidadAsignada { .. } => 5,
        Evento::UnidadEn { .. } => 6, Evento::UnidadAveriada { .. } => 7, Evento::PlanPropuesto { .. } => 8,
        Evento::PlanAprobado { .. } => 9, Evento::PlanRechazado { .. } => 10, Evento::PlanInvalidado { .. } => 11,
        Evento::PrioridadIncidente { .. } => 12, Evento::Deficit { .. } => 13, Evento::PatrullaAsignada { .. } => 14,
        Evento::NotificarPNP { .. } => 15, Evento::Cobertura { .. } => 16, Evento::SolicitudCruce { .. } => 17,
        Evento::CruceAcordado { .. } => 18, Evento::ReservaSolicitud { .. } => 19, Evento::CamaReservada { .. } => 20,
        Evento::CamasDisponibles { .. } => 21, Evento::Derivacion { .. } => 22, Evento::MensajeRadio { .. } => 23,
        Evento::ReporteDeCampo { .. } => 24, Evento::UnidadSinSenal { .. } => 25, Evento::SenalRecuperada { .. } => 26,
        Evento::OrdenConfirmada { .. } => 27, Evento::OrdenSinRespuesta { .. } => 28,
    }
}
const VARIANTES: usize = 29;

fn muestras() -> Vec<Value> {
    let incidente = r#""id":"INC-001","tipo":"incendio","nodo":6,"distrito":"Surco","gravedad":4,"nivel_emergencia":1,"codigo_incendio":2,"heridos":2"#;
    [
        format!(r#"{{"ev":"IncidenteReportado","t":10.0,"origen":"admision",{incidente}}}"#),
        r#"{"ev":"LlamadaDescartada","t":4.0,"origen":"admision","motivo":"llamada falsa"}"#.into(),
        r#"{"ev":"OrdenCierre","t":60.0,"origen":"simulador","arista":3,"motivo":"perímetro","duracion_s":600.0,"emisor":"MML"}"#.into(),
        r#"{"ev":"CalleCerrada","t":62.0,"origen":"infraestructura","arista":3,"motivo":"perímetro","emisor":"MML","latencia_s":45.0,"confiabilidad":0.9}"#.into(),
        r#"{"ev":"CalleReabierta","t":660.0,"origen":"infraestructura","arista":3}"#.into(),
        r#"{"ev":"UnidadAsignada","t":31.0,"origen":"despachador","unidad":"AMB-01","incidente":"INC-001","plan_id":1,"destino":"CLI-03","tipo_ambulancia":"III"}"#.into(),
        r#"{"ev":"UnidadEn","t":35.0,"origen":"ambulancia","unidad":"AMB-01","nodo":5,"restante_m":420.0}"#.into(),
        r#"{"ev":"UnidadAveriada","t":50.0,"origen":"ambulancia","unidad":"AMB-02","causa":"llanta"}"#.into(),
        r#"{"ev":"PlanPropuesto","t":20.0,"origen":"despachador","plan_id":1,"asignaciones":[{"unidad":"BOM-01","incidente":"INC-001"},{"unidad":"AMB-01","incidente":"INC-001","tipo_ambulancia":"III"}],"flujo":2,"demanda_total":3,"deficit":[{"incidente":"INC-001","tipo":"bomberos","faltan":1}]}"#.into(),
        r#"{"ev":"PlanAprobado","t":30.0,"origen":"comandante","plan_id":1}"#.into(),
        r#"{"ev":"PlanRechazado","t":30.0,"origen":"comandante","plan_id":2,"motivo":"ruta riesgosa"}"#.into(),
        r#"{"ev":"PlanInvalidado","t":70.0,"origen":"comandante","plan_id":1,"motivo":"vía cortada"}"#.into(),
        r#"{"ev":"PrioridadIncidente","t":10.0,"origen":"triaje","id":"INC-001","prioridad_base":5,"prioridad":1.0,"orden":1}"#.into(),
        r#"{"ev":"Deficit","t":20.0,"origen":"despachador","incidente":"INC-001","tipo":"bomberos","pedidas":4,"asignadas":3,"faltan":1}"#.into(),
        r#"{"ev":"PatrullaAsignada","t":21.0,"origen":"serenazgo","unidad":"SER-01","incidente":"INC-002"}"#.into(),
        r#"{"ev":"NotificarPNP","t":22.0,"origen":"serenazgo","incidente":"INC-002","motivo":"riña"}"#.into(),
        r#"{"ev":"Cobertura","t":0.0,"origen":"cobertura","puntos":[0,4],"zonas_cubiertas":5,"tmax_s":480.0}"#.into(),
        r#"{"ev":"SolicitudCruce","t":23.0,"origen":"serenazgo","unidad":"SER-01","de":"Surco","a":"San Borja","incidente":"INC-002","urgencia":true}"#.into(),
        r#"{"ev":"CruceAcordado","t":24.0,"origen":"consenso","unidad":"SER-01","de":"Surco","a":"San Borja","incidente":"INC-002","termino":3}"#.into(),
        r#"{"ev":"ReservaSolicitud","t":40.0,"origen":"ambulancia","unidad":"AMB-01","incidente":"INC-001","especialidad":"UCI","riesgo_vital":true}"#.into(),
        r#"{"ev":"CamaReservada","t":40.0,"origen":"clinicas","clinica":"CLI-03","cama":"Uci-1","incidente":"INC-001"}"#.into(),
        r#"{"ev":"CamasDisponibles","t":0.0,"origen":"clinicas","clinica":"CLI-03","libres":{"UCI":1,"EMERG":4,"GEN":10}}"#.into(),
        r#"{"ev":"Derivacion","t":45.0,"origen":"clinicas","de":"CLI-03","a":"CLI-05","motivo":"sin cupo Uci"}"#.into(),
        r#"{"ev":"MensajeRadio","t":40.0,"origen":"simulador","unidad":"AMB-01","texto":"atascado en Benavides, falla el motor"}"#.into(),
        r#"{"ev":"ReporteDeCampo","t":41.0,"origen":"enlace-de-campo","unidad":"AMB-01","categoria":"Averia","nodo":5,"detalle":"falla el motor","confianza":0.86}"#.into(),
        r#"{"ev":"UnidadSinSenal","t":95.0,"origen":"enlace-de-campo","unidad":"AMB-02","ultimo_nodo":5,"silencio_s":35.0}"#.into(),
        r#"{"ev":"SenalRecuperada","t":105.0,"origen":"enlace-de-campo","unidad":"AMB-02","nodo":6}"#.into(),
        r#"{"ev":"OrdenConfirmada","t":32.0,"origen":"enlace-de-campo","unidad":"AMB-01","incidente":"INC-001","intentos":1}"#.into(),
        r#"{"ev":"OrdenSinRespuesta","t":52.0,"origen":"enlace-de-campo","unidad":"AMB-03","incidente":"INC-001","intentos":3}"#.into(),
    ]
    .iter()
    .map(|json| {
        let m: Mensaje = serde_json::from_str(json).unwrap_or_else(|e| panic!("{json}: {e}"));
        serde_json::to_value(&m).unwrap()
    })
    .collect()
}

#[test]
fn hay_una_muestra_por_variante_y_en_orden() {
    let muestras = muestras();
    assert_eq!(muestras.len(), VARIANTES);
    for (i, valor) in muestras.iter().enumerate() {
        let m: Mensaje = serde_json::from_value(valor.clone()).unwrap();
        assert_eq!(indice(&m.evento), i, "{}", m.evento.nombre());
    }
}

#[test]
fn fixture_de_eventos_al_dia() {
    comparar_o_actualizar("eventos.json", &Value::Array(muestras()));
}

#[test]
fn registros_dorados_al_dia() {
    let (catalogo, datos) = (Catalogo::incluido().unwrap(), Datos::incluidos().unwrap());
    for ficha in catalogo.fichas().iter().filter(|f| f.ejecutable) {
        let registro = correr(catalogo.buscar(&ficha.nombre).unwrap(), &datos).unwrap();
        comparar_o_actualizar(&format!("{}.registro.json", ficha.nombre), &serde_json::to_value(registro).unwrap());
    }
}
