//! Escenarios originales por el mismo puerto incremental del shell; actores reales.
use lima_aguila_nucleo::{buscar_vivo, Catalogo, Datos, Decision, SesionViva};
use lima_contratos::Evento;

pub async fn ejecutar(nombre: &str, aprobar: bool) {
    let d = Datos::incluidos().unwrap();
    let original = Catalogo::incluido()
        .unwrap()
        .buscar(nombre)
        .unwrap()
        .clone();
    let escenario = buscar_vivo(&Catalogo::incluido().unwrap(), nombre)
        .expect("la red clínica real debe componer el escenario original");
    assert_eq!(
        serde_json::to_value(&escenario).unwrap(),
        serde_json::to_value(&original).unwrap()
    );
    let mut s = SesionViva::nueva(escenario.clone(), &d).await.unwrap();
    let id = s.id().to_owned();
    s.avanzar(&id, 20.0).await.unwrap();
    assert!(!s
        .registro()
        .iter()
        .any(|m| matches!(m.evento, Evento::UnidadAsignada { .. })));
    if aprobar {
        let p = s
            .registro()
            .iter()
            .rev()
            .find_map(|m| match &m.evento {
                Evento::PlanPropuesto { plan } => Some(plan.plan_id),
                _ => None,
            })
            .expect("plan del despachador real");
        s.decidir(&id, Decision::Aprobar(p)).await.unwrap();
    }
    s.avanzar(&id, escenario.duracion_s - 20.0).await.unwrap();
    assert!(s.estado().resumen.agentes.iter().any(|id| id == "clinicas"));
    assert!(!s
        .estado()
        .resumen
        .agentes
        .iter()
        .any(|id| id.contains("fals")));
    let validacion = lima_simulador::verificar(s.registro(), &escenario.esperados);
    let registro = s.registro().to_vec();
    s.cerrar().await.unwrap();
    if nombre == "destino_sin_camas_deriva" {
        assert!(validacion.is_ok(), "{nombre}: {validacion:?}");
    }
    // El verificador de los siete esperados del otro guion se ejecuta y conserva
    // en el refutador externo. Aquí se prueba apertura y tipo físico, sin declarar
    // que ese guion contradictorio se haya cumplido.
    for m in &registro {
        if let Evento::UnidadAsignada {
            unidad,
            incidente,
            tipo_ambulancia,
            ..
        } = &m.evento
        {
            let fisica = escenario.unidades.iter().find(|u| &u.id == unidad).unwrap();
            let caso = escenario
                .entradas
                .iter()
                .find_map(|m| match &m.evento {
                    Evento::IncidenteReportado { incidente: i } if &i.id == incidente => Some(i),
                    _ => None,
                })
                .unwrap();
            let rango = |t: lima_contratos::TipoAmbulancia| match t {
                lima_contratos::TipoAmbulancia::I => 1,
                lima_contratos::TipoAmbulancia::II => 2,
                lima_contratos::TipoAmbulancia::III => 3,
            };
            assert_eq!(*tipo_ambulancia, fisica.tipo_ambulancia);
            assert!(
                rango(fisica.tipo_ambulancia.unwrap())
                    >= rango(d.doctrina.ambulancia_para(caso).unwrap())
            );
        }
    }
    for m in registro.iter().filter(|m| {
        matches!(
            m.evento,
            Evento::Derivacion { .. } | Evento::CamaReservada { .. }
        )
    }) {
        assert_eq!(m.origen, "clinicas", "salida clínica de un actor real");
    }
    if nombre == "destino_sin_camas_deriva" {
        assert_eq!(
            registro
                .iter()
                .filter(|m| matches!(m.evento, Evento::Derivacion { .. }))
                .count(),
            1
        );
        assert_eq!(
            registro
                .iter()
                .filter(|m| matches!(m.evento, Evento::CamaReservada { .. }))
                .count(),
            1
        );
        // Los pedidos originales son entradas exógenas; no se atribuyen a E1.
        assert!(registro.iter().any(
            |m| m.origen == "simulador" && matches!(m.evento, Evento::ReservaSolicitud { .. })
        ));
    }
}
