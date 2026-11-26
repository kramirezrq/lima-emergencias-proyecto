use crate::dominio::*;
use crate::error::ErrorDeContrato;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ReglaIncidente {
    #[serde(default)] pub prioridad_base: Option<u8>,
    #[serde(default)] pub demanda: Option<Demanda>,
    #[serde(default)] pub opcional: Option<Demanda>,
    #[serde(default)] pub notificar: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ReglaTriaje {
    pub prioridad_base: u8,
    pub ambulancia: TipoAmbulancia,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum CruceSerenazgo { Nunca, SoloUrgenciaMismaProvincia, Siempre }

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct CruceDeDistrito {
    pub serenazgo: CruceSerenazgo,
    pub policia: bool,
    pub bomberos: bool,
    pub samu: bool,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Reglas {
    pub max_unidades_por_incidente: u8,
    pub reserva_minima: Demanda,
    pub indisponibilidad_base_flota: f32,
    pub permitir_cruce_distrito: CruceDeDistrito,
    pub requiere_aprobacion: bool,
    pub permitir_invalidar_plan_aprobado: bool,
    pub nivel_emergencia_max_simulado: u8,
}

/// Parámetros del enlace de campo (E10). Son supuestos de diseño: ninguna norma pública los fija.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Enlace {
    /// Segundos sin `UnidadEn` antes de declarar `UnidadSinSenal`.
    pub silencio_max_s: f64,
    /// Segundos que se espera el acuse de una orden antes de reintentar.
    pub confirmacion_max_s: f64,
    pub reintentos_max: u8,
    /// Probabilidad de que un mensaje de radio se pierda (0 a 1).
    pub perdida_radio: f32,
    /// Bajo esta confianza el reporte de radio se marca «DUDOSO:» y no dispara `UnidadAveriada`.
    pub confianza_min: f32,
    /// Mejoras opcionales sin modelo de lenguaje (umbral adaptativo, posición estimada).
    pub mejoras: bool,
}

impl Default for Enlace {
    fn default() -> Self {
        Self { silencio_max_s: 30.0, confirmacion_max_s: 10.0, reintentos_max: 2, perdida_radio: 0.05, confianza_min: 0.6, mejoras: false }
    }
}

/// Doctrina de despacho v2. Los campos sin norma pública se listan en `supuestos`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Doctrina {
    pub version: u32,
    pub fecha: String,
    #[serde(default)] pub supuestos: Vec<String>,
    #[serde(default)] pub respaldo_normativo: BTreeMap<String, String>,
    pub tiempo_max_respuesta_s: BTreeMap<Tipo, u32>,
    pub incidentes: BTreeMap<Tipo, ReglaIncidente>,
    pub codigos_incendio: BTreeMap<u8, Demanda>,
    pub triaje_nts042: BTreeMap<Triaje, ReglaTriaje>,
    pub reglas: Reglas,
    /// Opcional: una doctrina sin `enlace` usa los valores por defecto.
    #[serde(default)] pub enlace: Enlace,
}

impl Doctrina {
    pub fn desde_json(texto: &str) -> Result<Self, ErrorDeContrato> {
        let doctrina: Self = serde_json::from_str(texto)?;
        doctrina.validar()?;
        Ok(doctrina)
    }

    pub fn validar(&self) -> Result<(), ErrorDeContrato> {
        let falta = |m: String| Err(ErrorDeContrato::DoctrinaIncompleta(m));
        for tipo in Tipo::TODOS {
            if !self.tiempo_max_respuesta_s.contains_key(&tipo) { return falta(format!("sin tiempo máximo para {tipo:?}")); }
            let Some(regla) = self.incidentes.get(&tipo) else { return falta(format!("sin regla para {tipo:?}")); };
            let derivado = matches!(tipo, Tipo::Incendio | Tipo::Medico);
            if !derivado && (regla.prioridad_base.is_none() || regla.demanda.is_none()) {
                return falta(format!("{tipo:?} necesita prioridad_base y demanda"));
            }
        }
        if !self.codigos_incendio.contains_key(&1) { return falta("falta el código de incendio 1".into()); }
        for triaje in [Triaje::I, Triaje::II, Triaje::III, Triaje::IV] {
            if !self.triaje_nts042.contains_key(&triaje) { return falta(format!("falta triaje {triaje:?}")); }
        }
        let e = &self.enlace;
        if !(e.silencio_max_s > 0.0 && e.confirmacion_max_s > 0.0) { return falta("enlace: los tiempos deben ser positivos".into()); }
        if !(0.0..=1.0).contains(&e.perdida_radio) || !(0.0..=1.0).contains(&e.confianza_min) {
            return falta("enlace: perdida_radio y confianza_min van de 0 a 1".into());
        }
        Ok(())
    }

    /// Unidades que pide el incidente según la doctrina.
    pub fn demanda_para(&self, incidente: &Incidente) -> Demanda {
        if incidente.tipo == Tipo::Incendio {
            let tope = self.codigos_incendio.keys().next_back().copied().unwrap_or(1);
            let codigo = incidente.codigo_incendio.unwrap_or(1).clamp(1, tope);
            return self.codigos_incendio.get(&codigo).cloned().unwrap_or_default();
        }
        if incidente.tipo == Tipo::Medico {
            return Demanda::from([(TipoUnidad::Ambulancia, 1)]);
        }
        self.incidentes.get(&incidente.tipo).and_then(|r| r.demanda.clone()).unwrap_or_default()
    }

    /// Prioridad de 1 a 5. En incidentes médicos sale del triaje; si no hay triaje, de la gravedad.
    pub fn prioridad_base(&self, incidente: &Incidente) -> u8 {
        if incidente.tipo == Tipo::Medico {
            return incidente.triaje
                .and_then(|t| self.triaje_nts042.get(&t))
                .map(|r| r.prioridad_base)
                .unwrap_or(incidente.gravedad.clamp(1, 5));
        }
        self.incidentes.get(&incidente.tipo).and_then(|r| r.prioridad_base).unwrap_or(1)
    }

    /// Tipo de ambulancia que corresponde al triaje del incidente.
    pub fn ambulancia_para(&self, incidente: &Incidente) -> Option<TipoAmbulancia> {
        incidente.triaje.and_then(|t| self.triaje_nts042.get(&t)).map(|r| r.ambulancia)
    }
}

#[cfg(test)]
mod pruebas {
    use super::*;
    use crate::ids::*;

    fn doctrina() -> Doctrina {
        Doctrina::desde_json(include_str!("../../datos/doctrina.json")).expect("doctrina.json debe cargar")
    }

    fn incidente(tipo: Tipo) -> Incidente {
        Incidente {
            id: IncidenteId::nuevo("INC-001"), tipo, nodo: NodoId(1), distrito: "Surco".into(),
            gravedad: 3, nivel_emergencia: 1, codigo_incendio: None, triaje: None, heridos: 0, demanda: Demanda::new(),
        }
    }

    #[test]
    fn carga_y_valida() { let _ = doctrina(); }

    #[test]
    fn el_enlace_trae_sus_parametros() {
        let e = doctrina().enlace;
        assert_eq!((e.silencio_max_s, e.confirmacion_max_s, e.reintentos_max), (30.0, 10.0, 2));
        assert_eq!(e, Enlace::default());
    }

    #[test]
    fn sin_bloque_enlace_usa_los_valores_por_defecto() {
        let mut v: serde_json::Value = serde_json::from_str(include_str!("../../datos/doctrina.json")).unwrap();
        v.as_object_mut().unwrap().remove("enlace");
        let d = Doctrina::desde_json(&v.to_string()).expect("carga sin enlace");
        assert_eq!(d.enlace, Enlace::default());
    }

    #[test]
    fn una_perdida_de_radio_fuera_de_rango_se_rechaza() {
        let mut v: serde_json::Value = serde_json::from_str(include_str!("../../datos/doctrina.json")).unwrap();
        v["enlace"]["perdida_radio"] = serde_json::json!(1.5);
        assert!(Doctrina::desde_json(&v.to_string()).is_err());
    }

    #[test]
    fn incendio_codigo_3_pide_once_unidades() {
        let mut i = incidente(Tipo::Incendio);
        i.codigo_incendio = Some(3);
        let total: u8 = doctrina().demanda_para(&i).values().sum();
        assert_eq!(total, 11);
    }

    #[test]
    fn triaje_i_es_prioridad_5_y_ambulancia_iii() {
        let mut i = incidente(Tipo::Medico);
        i.triaje = Some(Triaje::I);
        let d = doctrina();
        assert_eq!(d.prioridad_base(&i), 5);
        assert_eq!(d.ambulancia_para(&i), Some(TipoAmbulancia::III));
    }

    #[test]
    fn el_tope_cubre_el_codigo_3() {
        let d = doctrina();
        let mut i = incidente(Tipo::Incendio);
        i.codigo_incendio = Some(3);
        let total: u8 = d.demanda_para(&i).values().sum();
        assert!(total <= d.reglas.max_unidades_por_incidente);
    }
}
