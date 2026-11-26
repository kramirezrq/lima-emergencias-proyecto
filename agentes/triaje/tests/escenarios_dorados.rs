use agente_triaje::Triaje;
use lima_contratos::{Doctrina, MapaDeLima, Mensaje};
use lima_falsos::ClinicaFalsa;
use lima_simulador::{verificar, Escenario, Simulador};

const DORADOS: [&str; 2] = [
    include_str!("../escenarios/triaje_medico_con_clinica.json"),
    include_str!("../escenarios/empates_duplicados_y_reporte_invalido.json"),
];

fn ejecutar(escenario: &Escenario) -> Vec<Mensaje> {
    let doctrina = Doctrina::desde_json(include_str!("../../../datos/doctrina.json")).unwrap();
    let mapa = MapaDeLima::desde_json(include_str!("../../../datos/mapa_ejemplo.json")).unwrap();
    let mut sim = Simulador::nuevo(&mapa, &doctrina, escenario.tick_s, escenario.duracion_s);
    sim.registrar(Box::new(Triaje::default()));
    for c in &escenario.clinicas {
        sim.registrar(Box::new(ClinicaFalsa::nueva(
            &c.id,
            c.libres,
            c.derivar_a.as_deref(),
        )));
    }
    for m in &escenario.entradas {
        sim.inyectar(m.clone());
    }
    sim.ejecutar().unwrap()
}

#[test]
fn dos_dorados_cumplen_salidas_completas_y_son_reproducibles() {
    for json in DORADOS {
        let escenario: Escenario = serde_json::from_str(json).unwrap();
        let valor: serde_json::Value = serde_json::from_str(json).unwrap();
        let esperadas: Vec<Mensaje> = serde_json::from_value(valor["salidas_e6"].clone()).unwrap();
        let registro = ejecutar(&escenario);
        verificar(&registro, &escenario.esperados).unwrap();
        assert_eq!(registro, ejecutar(&escenario), "{}", escenario.nombre);
        let salidas: Vec<_> = registro
            .into_iter()
            .filter(|m| m.origen == "triaje")
            .collect();
        assert_eq!(salidas, esperadas, "{}", escenario.nombre);
    }
}
