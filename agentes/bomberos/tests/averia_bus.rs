mod comun;
use agente_bomberos::ErrorBomberos;
use comun::*;
use lima_contratos::*;

fn fallo(causa: &str, unidad: &str) -> Mensaje {
    Mensaje {
        t: 5.0,
        origen: "escenario".into(),
        evento: Evento::UnidadAveriada { unidad: UnidadId::nuevo(unidad), causa: causa.into() },
    }
}

#[test]
fn averia_del_bus_impide_resucitar_con_orden_tardia_o_fin_de_atencion() {
    let (m, d) = (mapa(), doctrina());
    let mut a = agentes(2);
    let ctx = Contexto { mapa: &m, doctrina: &d, ahora_s: 0.0 };
    enviar(&mut a, &orden(0.0, "BOM-000", "INC-1"), &ctx);
    let despues = Contexto { ahora_s: 5.0, ..ctx };
    assert!(enviar(&mut a, &fallo("motor", "BOM-000"), &despues).is_empty());
    assert!(enviar(&mut a, &fallo("duplicada", "BOM-000"), &despues).is_empty());
    assert!(!a[0].finalizar_atencion(&IncidenteId::nuevo("INC-1")).unwrap());
    assert!(enviar(&mut a, &orden(6.0, "BOM-000", "INC-2"), &Contexto { ahora_s: 6.0, ..ctx }).is_empty());
    assert!(matches!(a[0].ultimo_error(), Some(ErrorBomberos::UnidadIndisponible(_))));
    assert!(!tick(&mut a, &Contexto { ahora_s: 100.0, ..ctx })
        .iter()
        .any(|e| matches!(e,Evento::UnidadEn{unidad,..}if unidad.0=="BOM-000")));
    assert_eq!(a[0].estado_flota().unwrap().indisponibles, vec![UnidadId::nuevo("BOM-000")]);
}

#[test]
fn averia_sin_causa_o_de_unidad_ajena_no_inhabilita_otra_maquina() {
    let (m, d) = (mapa(), doctrina());
    let mut a = agentes(2);
    let ctx = Contexto { mapa: &m, doctrina: &d, ahora_s: 5.0 };
    let antes = a[0].estado_flota().unwrap();
    assert!(enviar(&mut a, &fallo(" ", "BOM-000"), &ctx).is_empty());
    assert!(matches!(a[0].ultimo_error(), Some(ErrorBomberos::Configuracion(_))));
    assert_eq!(a[0].estado_flota().unwrap(), antes);
    assert!(enviar(&mut a, &fallo("motor", "AMB-000"), &ctx).is_empty());
    assert_eq!(a[0].estado_flota().unwrap(), antes);
}
