//! Escenarios dorados con el E9 REAL: los dos nuestros y los dos del profesor que hoy corren
//! con `ClinicaFalsa`. Si pasan, respetamos el contrato igual que el falso.
mod comun;
use comun::{correr, escenario};
use lima_contratos::Evento;
use lima_simulador::verificar;
use std::collections::BTreeMap;

const TODOS: [&str; 4] = [
    "nuestro/ultima_uci_dos_ambulancias",
    "nuestro/red_llena_riesgo_vital_espera",
    "destino_sin_camas_deriva",
    "incendio_con_heridos",
];

#[test]
fn los_escenarios_se_cumplen_con_el_e9_real() {
    for ruta in TODOS {
        let e = escenario(ruta);
        verificar(&correr(&e), &e.esperados).unwrap_or_else(|f| panic!("{ruta}: {f:#?}"));
    }
}

#[test]
fn la_corrida_es_determinista() {
    for ruta in TODOS {
        let e = escenario(ruta);
        assert_eq!(correr(&e), correr(&e), "{ruta}");
    }
}

/// Una cama solo puede volver a reservarse si antes se liberó. En estos escenarios la única
/// liberación posible es el vencimiento de la llegada (1 800 s después de reservar).
#[test]
fn ninguna_cama_en_dos_reservas_vivas() {
    for ruta in TODOS {
        let mut vista: BTreeMap<(String, String), f64> = BTreeMap::new();
        for m in correr(&escenario(ruta)) {
            let Evento::CamaReservada { clinica, cama, .. } = m.evento else { continue };
            if let Some(antes) = vista.insert((clinica.0.clone(), cama.0.clone()), m.t) {
                assert!(m.t - antes >= 1_800.0, "{ruta}: {clinica} {cama} reservada en {antes} y en {}", m.t);
            }
        }
    }
}

#[test]
fn nuestros_escenarios_piden_el_agente_real() {
    for ruta in &TODOS[..2] {
        assert_eq!(escenario(ruta).requiere, vec!["clinicas".to_string()], "{ruta}");
    }
}
