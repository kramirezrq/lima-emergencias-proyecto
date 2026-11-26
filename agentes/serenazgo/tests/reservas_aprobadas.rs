mod comun;
use agente_serenazgo::Serenazgo;
use comun::*;
use lima_contratos::*;

fn flota() -> Serenazgo {
    Serenazgo::con_flota(territorio(), vec![unidad("SER-A", 0), unidad("SER-Z", 6)])
}
fn asignar(unidad: &str, incidente: &str) -> Mensaje {
    mensaje(
        0.0,
        Evento::UnidadAsignada {
            unidad: UnidadId::nuevo(unidad),
            incidente: IncidenteId::nuevo(incidente),
            plan_id: Some(PlanId(1)),
            destino: None,
            tipo_ambulancia: None,
        },
    )
}

#[test]
fn orden_aprobada_libera_las_preselecciones_no_elegidas_del_mismo_incidente() {
    let (mapa, doctrina) = (mapa(), doctrina());
    let mut s = flota();
    let ctx = Contexto { mapa: &mapa, doctrina: &doctrina, ahora_s: 0.0 };
    s.manejar(&reporte("I-1", 6), &ctx);
    assert!(s.ocupada(&UnidadId::nuevo("SER-Z")));
    assert!(!s.ocupada(&UnidadId::nuevo("SER-A")));
    s.manejar(&asignar("SER-A", "I-1"), &ctx);
    assert!(s.ocupada(&UnidadId::nuevo("SER-A")));
    assert!(!s.ocupada(&UnidadId::nuevo("SER-Z")));
    s.manejar(&reporte("I-2", 2), &ctx);
    assert!(s
        .manejar(&asignar("SER-Z", "I-2"), &ctx)
        .iter()
        .any(|e| matches!(e, Evento::UnidadEn { unidad, .. } if unidad.0=="SER-Z")));
}

#[test]
fn orden_sustituye_la_sugerencia_de_otra_rina_pero_no_un_trabajo_firme() {
    let (mapa, doctrina) = (mapa(), doctrina());
    let mut s = agente();
    let ctx = Contexto { mapa: &mapa, doctrina: &doctrina, ahora_s: 0.0 };
    s.manejar(&reporte("I-1", 9), &ctx);
    s.manejar(&reporte("I-2", 2), &ctx);
    assert!(s.manejar(&asignar("SER-1", "I-2"), &ctx).iter().any(|e| matches!(e, Evento::UnidadEn { .. })));
    assert!(s.manejar(&asignar("SER-1", "I-1"), &ctx).is_empty());
    let fin = s.al_tick(&Contexto { ahora_s: 120.0, ..ctx });
    assert!(fin.iter().any(|e| matches!(e, Evento::UnidadEn { nodo: NodoId(2), restante_m: 0.0, .. })));
}

#[test]
fn orden_desconocida_o_inalcanzable_no_descarta_sugerencias_validas() {
    let (mapa, doctrina) = (mapa(), doctrina());
    let mut s = flota();
    let ctx = Contexto { mapa: &mapa, doctrina: &doctrina, ahora_s: 0.0 };
    s.manejar(&reporte("I-1", 6), &ctx);
    assert!(s.manejar(&asignar("DESCONOCIDA", "I-1"), &ctx).is_empty());
    assert!(s.manejar(&asignar("SER-A", "INEXISTENTE"), &ctx).is_empty());
    assert!(s.ocupada(&UnidadId::nuevo("SER-Z")));
    let mut sin_caminos = mapa.clone();
    sin_caminos.aristas.clear();
    assert!(s.manejar(&asignar("SER-A", "I-1"), &Contexto { mapa: &sin_caminos, ..ctx }).is_empty());
    assert!(s.ocupada(&UnidadId::nuevo("SER-Z")));
}

#[test]
fn doctrina_sin_aprobacion_inicia_y_protege_el_trabajo_ya_autorizado_localmente() {
    let (mapa, mut doctrina) = (mapa(), doctrina());
    doctrina.reglas.requiere_aprobacion = false;
    let mut s = agente();
    let ctx = Contexto { mapa: &mapa, doctrina: &doctrina, ahora_s: 0.0 };
    assert!(s.manejar(&reporte("I-1", 9), &ctx).iter().any(|e| matches!(e, Evento::UnidadEn { .. })));
    s.manejar(&reporte("I-2", 2), &ctx);
    assert!(s.manejar(&asignar("SER-1", "I-2"), &ctx).is_empty());
    let llegada = s.al_tick(&Contexto { ahora_s: 120.0, ..ctx });
    assert!(llegada.iter().any(|e| matches!(e, Evento::UnidadEn { nodo: NodoId(9), restante_m: 0.0, .. })));
}
