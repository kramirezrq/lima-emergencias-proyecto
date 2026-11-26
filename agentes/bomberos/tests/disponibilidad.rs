mod comun;
use agente_bomberos::{Bomberos, ErrorBomberos};
use comun::*;
use lima_contratos::*;

#[test]
fn nominal_de_mil_con_tasa_treinta_deja_setecientas_disponibles() {
    let doctrina = doctrina();
    let mut flota = unidades(1000);
    let original =
        Bomberos::flota_nominal(flota.clone(), vec![], &doctrina, 42).unwrap()[0].estado_flota().unwrap();
    assert_eq!((original.libres.len(), original.indisponibles.len()), (700, 300));
    flota.reverse();
    let invertida = Bomberos::flota_nominal(flota, vec![], &doctrina, 42).unwrap()[0].estado_flota().unwrap();
    assert_eq!(original, invertida);
    let otra =
        Bomberos::flota_nominal(unidades(1000), vec![], &doctrina, 43).unwrap()[0].estado_flota().unwrap();
    assert_ne!(original.indisponibles, otra.indisponibles);
}

#[test]
fn tasas_invalidas_no_se_convierten_en_flota_libre() {
    for tasa in [-0.1, 1.1, f32::NAN, f32::INFINITY] {
        let mut doctrina = doctrina();
        doctrina.reglas.indisponibilidad_base_flota = tasa;
        assert!(matches!(
            Bomberos::flota_nominal(unidades(3), vec![], &doctrina, 42),
            Err(ErrorBomberos::TasaInvalida)
        ));
    }
}

#[test]
fn indisponible_inicial_avisa_una_sola_vez_y_no_se_asigna() {
    let (mapa, mut doctrina) = (mapa(), doctrina());
    doctrina.reglas.indisponibilidad_base_flota = 1.0;
    let mut miembros =
        Bomberos::flota_nominal(unidades(1), vec![incendio("INC-1", 2)], &doctrina, 42).unwrap();
    let ctx = Contexto { mapa: &mapa, doctrina: &doctrina, ahora_s: 0.0 };
    let avisos = tick(&mut miembros, &ctx);
    assert_eq!(avisos.iter().filter(|e| matches!(e, Evento::UnidadAveriada { .. })).count(), 1);
    assert!(tick(&mut miembros, &Contexto { ahora_s: 1.0, ..ctx }).is_empty());
    assert!(
        enviar(&mut miembros, &orden(2.0, "BOM-000", "INC-1"), &Contexto { ahora_s: 2.0, ..ctx }).is_empty()
    );
    assert!(matches!(miembros[0].ultimo_error(), Some(ErrorBomberos::UnidadIndisponible(_))));
    assert!(miembros[0].estado_flota().unwrap().ocupadas.is_empty());
}

#[test]
fn averia_explicita_se_avisa_una_vez_y_el_fin_no_la_reanima() {
    let (mapa, doctrina) = (mapa(), doctrina());
    let mut miembros = agentes(1);
    let ctx = Contexto { mapa: &mapa, doctrina: &doctrina, ahora_s: 0.0 };
    enviar(&mut miembros, &orden(0.0, "BOM-000", "INC-1"), &ctx);
    assert_eq!(miembros[0].averiar("falla simulada por la prueba").unwrap().len(), 1);
    assert!(miembros[0].averiar("duplicado").unwrap().is_empty());
    assert!(!miembros[0].finalizar_atencion(&IncidenteId::nuevo("INC-1")).unwrap());
    let eventos = tick(&mut miembros, &Contexto { ahora_s: 100.0, ..ctx });
    assert!(!eventos.iter().any(|e| matches!(e, Evento::UnidadEn { .. } | Evento::UnidadAveriada { .. })));
    assert_eq!(miembros[0].estado_flota().unwrap().indisponibles, vec![UnidadId::nuevo("BOM-000")]);
}

#[test]
fn flota_declarada_disponible_no_se_vuelve_a_descontar() {
    assert_eq!(
        Bomberos::flota_disponible(unidades(3), vec![]).unwrap()[0].estado_flota().unwrap().libres.len(),
        3
    );
    let mut doctrina = doctrina();
    doctrina.reglas.indisponibilidad_base_flota = 0.0;
    assert_eq!(
        Bomberos::flota_nominal(unidades(3), vec![], &doctrina, 1).unwrap()[0]
            .estado_flota()
            .unwrap()
            .libres
            .len(),
        3
    );
}
