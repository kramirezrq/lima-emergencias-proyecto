mod datos_triaje;
use agente_triaje::{ConfiguracionTriaje, Estimacion, Triaje};
use datos_triaje::{datos, reporte};
use lima_contratos::{Agente, Contexto, Evento, IncidenteId};
#[test]
fn manejar_calcula_cartera_sin_degradar_la_prioridad_clinica() {
    let cfg = ConfiguracionTriaje::nueva(
        1,
        vec![
            Estimacion { id: IncidenteId::nuevo("CRITICO"), costo: 100, valor: 1 },
            Estimacion { id: IncidenteId::nuevo("LEVE"), costo: 1, valor: 100 },
        ],
    )
    .unwrap();
    let mut a = Triaje::configurado(cfg);
    let (d, m) = datos();
    let ctx = Contexto { ahora_s: 0.0, doctrina: &d, mapa: &m };
    a.manejar(&reporte("CRITICO", 0.0, 5), &ctx);
    let out = a.manejar(&reporte("LEVE", 0.0, 1), &ctx);
    assert_eq!(a.cartera().unwrap().seleccionados, vec![IncidenteId::nuevo("LEVE")]);
    assert!(a.ultimo_error().is_none());
    assert!(
        matches!(&out[0],Evento::PrioridadIncidente{id,prioridad_base:5,prioridad:1.0,orden:1}if id.0=="CRITICO")
    );
    assert_eq!(out.len(), 2);
    assert!(out.iter().all(|e| matches!(e, Evento::PrioridadIncidente { .. })));
}
#[test]
fn una_estimacion_ausente_no_inventa_tiempos_ni_pierde_incidentes() {
    let mut a = Triaje::configurado(ConfiguracionTriaje::nueva(0, vec![]).unwrap());
    let (d, m) = datos();
    let ctx = Contexto { ahora_s: 0.0, doctrina: &d, mapa: &m };
    let out = a.manejar(&reporte("SIN-COSTO", 0.0, 4), &ctx);
    assert_eq!(out.len(), 1);
    assert!(a.cartera().is_none());
    assert!(a.ultimo_error().is_some());
}
#[test]
fn la_cartera_no_descarta_el_resto_de_la_cola() {
    let cfg = ConfiguracionTriaje::nueva(
        1,
        vec![
            Estimacion { id: IncidenteId::nuevo("A"), costo: 2, valor: 10 },
            Estimacion { id: IncidenteId::nuevo("B"), costo: 1, valor: 1 },
        ],
    )
    .unwrap();
    let mut a = Triaje::configurado(cfg);
    let (d, m) = datos();
    let ctx = Contexto { ahora_s: 0.0, doctrina: &d, mapa: &m };
    a.manejar(&reporte("A", 0.0, 3), &ctx);
    let out = a.manejar(&reporte("B", 0.0, 3), &ctx);
    assert!(matches!(&out[0],Evento::PrioridadIncidente{id,..}if id.0=="B"));
    assert_eq!(out.len(), 2);
    assert_eq!(a.cartera().unwrap().valor, 1);
}
