use lima_contratos::{Agente, Contexto, Doctrina, Evento, MapaDeLima, Mensaje, Unidad};
use lima_simulador::{ComandanteSimulado, DespachadorSimulado};

fn mundo() -> (MapaDeLima, Doctrina) {
    let mapa = MapaDeLima::desde_json(include_str!("../../datos/mapa_ejemplo.json")).unwrap();
    let doctrina = Doctrina::desde_json(include_str!("../../datos/doctrina.json")).unwrap();
    (mapa, doctrina)
}

fn ambulancias(cantidad: u32) -> Vec<Unidad> {
    (1..=cantidad)
        .map(|i| {
            let texto = format!(
                r#"{{"id":"AMB-0{i}","tipo":"ambulancia","nodo":{i},"distrito":"Surco","tipo_ambulancia":"II"}}"#
            );
            serde_json::from_str(&texto).unwrap()
        })
        .collect()
}

fn incidente(id: &str, nodo: u32, gravedad: u8) -> Mensaje {
    let texto = format!(
        r#"{{"t":10.0,"origen":"simulador","ev":"IncidenteReportado","id":"{id}","tipo":"medico","nodo":{nodo},"distrito":"Surco","gravedad":{gravedad},"nivel_emergencia":1}}"#
    );
    serde_json::from_str(&texto).unwrap()
}

fn mensaje(evento: Evento) -> Mensaje {
    Mensaje {
        t: 10.0,
        origen: "prueba".into(),
        evento,
    }
}

fn nombres(eventos: &[Evento]) -> Vec<String> {
    eventos.iter().map(|e| e.nombre()).collect()
}

#[test]
fn sin_plan_aprobado_no_hay_unidad_asignada() {
    let (mapa, doctrina) = mundo();
    let ctx = Contexto {
        ahora_s: 10.0,
        mapa: &mapa,
        doctrina: &doctrina,
    };
    let mut e5 = DespachadorSimulado::nuevo(&ambulancias(4));
    e5.manejar(&incidente("INC-1", 5, 5), &ctx);
    let salida = e5.al_tick(&ctx);
    assert_eq!(nombres(&salida), ["PlanPropuesto"]);
}

#[test]
fn con_plan_aprobado_asigna_y_deja_una_ambulancia_en_reserva() {
    let (mapa, doctrina) = mundo();
    let ctx = Contexto {
        ahora_s: 10.0,
        mapa: &mapa,
        doctrina: &doctrina,
    };
    let mut e5 = DespachadorSimulado::nuevo(&ambulancias(4));
    let mut e8 = ComandanteSimulado;
    for (i, id) in ["INC-1", "INC-2", "INC-3", "INC-4"].iter().enumerate() {
        e5.manejar(&incidente(id, i as u32 + 5, 3), &ctx);
    }
    let plan = e5.al_tick(&ctx);
    let aprobado = e8.manejar(&mensaje(plan[0].clone()), &ctx);
    let asignadas = e5.manejar(&mensaje(aprobado[0].clone()), &ctx);
    assert_eq!(
        asignadas.len(),
        3,
        "con 4 ambulancias y reserva de 1 se asignan 3"
    );
    assert!(
        e5.al_tick(&ctx).is_empty(),
        "el cuarto incidente espera: no queda unidad asignable"
    );
}

#[test]
fn una_sola_ambulancia_atiende_un_riesgo_vital_pero_no_un_caso_leve() {
    let (mapa, doctrina) = mundo();
    let ctx = Contexto {
        ahora_s: 10.0,
        mapa: &mapa,
        doctrina: &doctrina,
    };
    let mut leve = DespachadorSimulado::nuevo(&ambulancias(1));
    leve.manejar(&incidente("LEVE", 5, 3), &ctx);
    assert!(
        leve.al_tick(&ctx).is_empty(),
        "la reserva se respeta si no hay riesgo vital"
    );
    let mut critico = DespachadorSimulado::nuevo(&ambulancias(1));
    critico.manejar(&incidente("CRITICO", 5, 5), &ctx);
    assert_eq!(nombres(&critico.al_tick(&ctx)), ["PlanPropuesto"]);
}

#[test]
fn lo_mas_grave_se_atiende_primero() {
    let (mapa, doctrina) = mundo();
    let ctx = Contexto {
        ahora_s: 10.0,
        mapa: &mapa,
        doctrina: &doctrina,
    };
    let mut e5 = DespachadorSimulado::nuevo(&ambulancias(2)); // solo 1 asignable
    e5.manejar(&incidente("LEVE", 5, 2), &ctx);
    e5.manejar(&incidente("GRAVE", 6, 5), &ctx);
    let Evento::PlanPropuesto { plan } = e5.al_tick(&ctx).remove(0) else {
        panic!("se esperaba un plan")
    };
    assert_eq!(plan.asignaciones.len(), 1);
    assert_eq!(plan.asignaciones[0].incidente.0, "GRAVE");
    assert_eq!(plan.deficit.len(), 1);
}
