//! Escenario del profesor «4 ambulancias, 4 emergencias» con la ambulancia real de E1.
//! Lo que falta lo hacen los simulados: E6 (TriajeFalso), E5 (DespachadorSimulado),
//! E8 (ComandanteSimulado que aprueba el plan) y E9 (ClinicaFalsa).
use agente_ambulancia::Ambulancia;
use lima_contratos::{Doctrina, Evento, MapaDeLima, Mensaje, TipoUnidad};
use lima_falsos::{ClinicaFalsa, TriajeFalso};
use lima_simulador::{verificar, ComandanteSimulado, DespachadorSimulado, Escenario, Simulador};

fn escenario() -> Escenario {
    let texto = include_str!("../../../escenarios/cuatro_ambulancias_cuatro_emergencias.json");
    serde_json::from_str(texto).expect("escenario del profesor")
}

fn correr(e: &Escenario) -> Vec<Mensaje> {
    let mapa = MapaDeLima::desde_json(include_str!("../../../datos/mapa_ejemplo.json")).unwrap();
    let doctrina = Doctrina::desde_json(include_str!("../../../datos/doctrina.json")).unwrap();
    let mut sim = Simulador::nuevo(&mapa, &doctrina, e.tick_s, e.duracion_s);
    sim.registrar(Box::new(TriajeFalso::default()));
    sim.registrar(Box::new(DespachadorSimulado::nuevo(&e.unidades)));
    sim.registrar(Box::new(ComandanteSimulado));
    for u in e
        .unidades
        .iter()
        .filter(|u| u.tipo == TipoUnidad::Ambulancia)
    {
        sim.registrar(Box::new(Ambulancia::nueva(&u.id.0, u.nodo)));
    }
    for c in &e.clinicas {
        sim.registrar(Box::new(ClinicaFalsa::nueva(
            &c.id,
            c.libres,
            c.derivar_a.as_deref(),
        )));
    }
    e.entradas.iter().cloned().for_each(|m| sim.inyectar(m));
    sim.ejecutar().expect("simulación")
}

#[test]
fn se_cumple_el_escenario_del_profesor() {
    let e = escenario();
    verificar(&correr(&e), &e.esperados).unwrap_or_else(|f| panic!("{f:?}"));
}

#[test]
fn ninguna_ambulancia_recibe_dos_incidentes() {
    let mut vistas = Vec::new();
    for m in correr(&escenario()) {
        let Evento::UnidadAsignada { unidad, .. } = m.evento else {
            continue;
        };
        assert!(!vistas.contains(&unidad), "{unidad} asignada dos veces");
        vistas.push(unidad);
    }
    assert_eq!(
        vistas.len(),
        3,
        "con la reserva de 1 ambulancia se asignan 3 de 4"
    );
}

#[test]
fn las_asignadas_llegan_al_herido() {
    let llegadas = correr(&escenario())
        .into_iter()
        .filter(|m| matches!(&m.evento, Evento::ReservaSolicitud { .. }))
        .count();
    assert_eq!(llegadas, 3, "cada ambulancia asignada llega y pide cama");
}
