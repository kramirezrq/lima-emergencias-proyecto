mod comun;
use agente_serenazgo::{Serenazgo, Territorio};
use comun::*;
use lima_contratos::*;

#[test]
fn solo_una_confirmacion_explicita_y_del_incidente_correcto_libera_tras_llegada() {
    let (mapa, doctrina) = (mapa(), doctrina());
    let ctx = Contexto { mapa: &mapa, doctrina: &doctrina, ahora_s: 0.0 };
    let (unidad, incidente) = (UnidadId::nuevo("SER-1"), IncidenteId::nuevo("INC-1"));
    let mut agente = agente();
    agente.manejar(&reporte("INC-1", 9), &ctx);
    agente.manejar(&orden(0.0, "INC-1"), &ctx);
    assert!(!agente.finalizar_atencion(&unidad, &incidente));
    agente.al_tick(&Contexto { ahora_s: 120.0, ..ctx });
    assert!(agente.ocupada(&unidad));
    assert!(!agente.finalizar_atencion(&unidad, &IncidenteId::nuevo("OTRO")));
    assert!(agente.finalizar_atencion(&unidad, &incidente));
    assert!(!agente.ocupada(&unidad));
    assert!(!agente.finalizar_atencion(&unidad, &incidente));
    assert!(agente.manejar(&orden(121.0, "INC-1"), &Contexto { ahora_s: 121.0, ..ctx }).is_empty());
    assert!(agente.manejar(&reporte("INC-1", 9), &ctx).is_empty());
    assert!(agente
        .manejar(&reporte("INC-2", 2), &Contexto { ahora_s: 122.0, ..ctx })
        .iter()
        .any(|e| matches!(e, Evento::PatrullaAsignada { .. })));
}

#[test]
fn una_reserva_no_autorizada_no_se_declara_atendida_sin_moverse() {
    let (mapa, doctrina) = (mapa(), doctrina());
    let ctx = Contexto { mapa: &mapa, doctrina: &doctrina, ahora_s: 0.0 };
    let mut agente = agente();
    agente.manejar(&reporte("INC-1", 2), &ctx);
    assert!(!agente.finalizar_atencion(&UnidadId::nuevo("SER-1"), &IncidenteId::nuevo("INC-1")));
    assert!(agente.ocupada(&UnidadId::nuevo("SER-1")));
}

#[test]
fn la_llegada_anula_el_residuo_decimal_de_la_distancia() {
    let (mut mapa, doctrina) = (mapa(), doctrina());
    mapa.nodos.retain(|n| n.id.0 < 4);
    mapa.aristas.retain(|a| a.id.0 < 3);
    for (arista, largo) in mapa.aristas.iter_mut().zip([0.1, 0.2, 0.3]) {
        arista.largo_m = largo;
    }
    let mut agente = Serenazgo::con_flota(
        Territorio::nuevo("Distrito de prueba", (0..4).map(NodoId)).unwrap(),
        vec![unidad("SER-1", 0)],
    );
    let ctx = Contexto { mapa: &mapa, doctrina: &doctrina, ahora_s: 0.0 };
    agente.manejar(&reporte("INC-1", 3), &ctx);
    agente.manejar(&orden(0.0, "INC-1"), &ctx);
    let llegada = agente.al_tick(&Contexto { ahora_s: 1.0, ..ctx });
    assert!(llegada.iter().any(|e| matches!(e, Evento::UnidadEn { nodo: NodoId(3), restante_m: 0.0, .. })));
    assert!(agente.finalizar_atencion(&UnidadId::nuevo("SER-1"), &IncidenteId::nuevo("INC-1")));
}
