use crate::dominio::*;
use crate::ids::*;
use serde::{Deserialize, Serialize};

/// Quién ordena un cierre de calle.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum Emisor { Mml, Atu, Pnp, Distrito }

/// Lo único que viaja entre agentes. Los nombres marcados se fijaron al entregar los contratos.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "ev")]
pub enum Evento {
    IncidenteReportado { #[serde(flatten)] incidente: Incidente },
    LlamadaDescartada { motivo: String },
    OrdenCierre { arista: AristaId, motivo: String, #[serde(default)] duracion_s: Option<f64>, emisor: Emisor },
    CalleCerrada { arista: AristaId, motivo: String, emisor: Emisor, latencia_s: f64, confiabilidad: f32 },
    CalleReabierta { arista: AristaId },
    UnidadAsignada {
        unidad: UnidadId,
        incidente: IncidenteId,
        #[serde(default)] plan_id: Option<PlanId>,
        #[serde(default)] destino: Option<ClinicaId>,
        #[serde(default)] tipo_ambulancia: Option<TipoAmbulancia>,
    },
    UnidadEn { unidad: UnidadId, nodo: NodoId, restante_m: f64 },
    UnidadAveriada { unidad: UnidadId, causa: String },
    PlanPropuesto { #[serde(flatten)] plan: Plan },
    PlanAprobado { plan_id: PlanId },
    PlanRechazado { plan_id: PlanId, motivo: String },
    PlanInvalidado { plan_id: PlanId, motivo: String },
    PrioridadIncidente { id: IncidenteId, prioridad_base: u8, prioridad: f32, orden: u32 },
    Deficit { incidente: IncidenteId, tipo: TipoUnidad, pedidas: u8, asignadas: u8, faltan: u8 },
    PatrullaAsignada { unidad: UnidadId, incidente: IncidenteId },
    NotificarPNP { incidente: IncidenteId, motivo: String },
    Cobertura { puntos: Vec<NodoId>, zonas_cubiertas: u32, tmax_s: f64 },
    SolicitudCruce { unidad: UnidadId, de: String, a: String, incidente: IncidenteId, urgencia: bool },
    CruceAcordado { unidad: UnidadId, de: String, a: String, incidente: IncidenteId, termino: u64 },
    ReservaSolicitud { unidad: UnidadId, incidente: IncidenteId, especialidad: Especialidad, riesgo_vital: bool },
    CamaReservada { clinica: ClinicaId, cama: CamaId, incidente: IncidenteId },
    CamasDisponibles { clinica: ClinicaId, libres: Libres },
    Derivacion { de: ClinicaId, a: ClinicaId, motivo: String },
    /// E10: texto de una transmisión de radio de la unidad (lo genera el simulador, o la voz a texto).
    MensajeRadio { unidad: UnidadId, texto: String },
    /// E10: el mensaje de radio ya clasificado. Con `confianza` baja el `detalle` empieza con «DUDOSO:».
    ReporteDeCampo { unidad: UnidadId, categoria: CategoriaRadio, #[serde(default)] nodo: Option<NodoId>, detalle: String, confianza: f32 },
    /// E10: la unidad lleva más de `enlace.silencio_max_s` sin reportar posición.
    UnidadSinSenal { unidad: UnidadId, ultimo_nodo: NodoId, silencio_s: f64 },
    SenalRecuperada { unidad: UnidadId, nodo: NodoId },
    /// E10: la unidad acusó recibo de su orden.
    OrdenConfirmada { unidad: UnidadId, incidente: IncidenteId, intentos: u8 },
    /// E10: se agotaron los reintentos sin acuse.
    OrdenSinRespuesta { unidad: UnidadId, incidente: IncidenteId, intentos: u8 },
}

impl Evento {
    /// Nombre del evento tal como aparece en el JSON (`"ev"`).
    pub fn nombre(&self) -> String {
        serde_json::to_value(self)
            .ok()
            .and_then(|v| v.get("ev").and_then(|e| e.as_str().map(String::from)))
            .unwrap_or_default()
    }
}

/// Sobre con el que viaja cada evento: instante de simulación y quién lo emitió.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Mensaje {
    pub t: f64,
    #[serde(default)]
    pub origen: String,
    #[serde(flatten)]
    pub evento: Evento,
}

#[cfg(test)]
mod pruebas {
    use super::*;

    #[test]
    fn unidad_asignada_del_documento() {
        let json = r#"{"ev":"UnidadAsignada","t":12.0,"unidad":"AMB-02","incidente":"INC-017","destino":"CLI-03","tipo_ambulancia":"III"}"#;
        let m: Mensaje = serde_json::from_str(json).unwrap();
        assert_eq!(m.t, 12.0);
        assert_eq!(m.evento.nombre(), "UnidadAsignada");
    }

    #[test]
    fn incidente_plano_y_ida_y_vuelta() {
        let json = r#"{"ev":"IncidenteReportado","t":150.0,"id":"INC-031","tipo":"rina","distrito":"Surco","nodo":95,"gravedad":2,"nivel_emergencia":1}"#;
        let m: Mensaje = serde_json::from_str(json).unwrap();
        let de_nuevo: Mensaje = serde_json::from_str(&serde_json::to_string(&m).unwrap()).unwrap();
        assert_eq!(m, de_nuevo);
    }

    #[test]
    fn eventos_de_e10_del_documento() {
        for json in [
            r#"{"ev":"MensajeRadio","t":140.0,"unidad":"AMB-02","texto":"atascado en Benavides, falla el motor"}"#,
            r#"{"ev":"ReporteDeCampo","t":141.0,"unidad":"AMB-02","categoria":"Averia","nodo":412,"detalle":"falla el motor","confianza":0.86}"#,
            r#"{"ev":"ReporteDeCampo","t":141.0,"unidad":"AMB-02","categoria":"Otro","detalle":"DUDOSO: ruido","confianza":0.2}"#,
            r#"{"ev":"UnidadSinSenal","t":135.0,"unidad":"AMB-02","ultimo_nodo":412,"silencio_s":35.0}"#,
            r#"{"ev":"SenalRecuperada","t":150.0,"unidad":"AMB-02","nodo":413}"#,
            r#"{"ev":"OrdenConfirmada","t":14.0,"unidad":"AMB-02","incidente":"INC-017","intentos":1}"#,
            r#"{"ev":"OrdenSinRespuesta","t":40.0,"unidad":"AMB-02","incidente":"INC-017","intentos":3}"#,
        ] {
            let m: Mensaje = serde_json::from_str(json).unwrap_or_else(|e| panic!("{json}: {e}"));
            let de_nuevo: Mensaje = serde_json::from_str(&serde_json::to_string(&m).unwrap()).unwrap();
            assert_eq!(m, de_nuevo, "{json}");
        }
    }

    #[test]
    fn cierre_con_emisor() {
        let json = r#"{"ev":"CalleCerrada","t":90.0,"arista":57,"motivo":"buzo","emisor":"MML","latencia_s":45.0,"confiabilidad":0.9}"#;
        assert!(serde_json::from_str::<Mensaje>(json).is_ok());
    }
}
