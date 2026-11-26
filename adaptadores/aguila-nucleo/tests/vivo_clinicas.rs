//! Propiedades de la composición clínica viva.
mod comun_clinicas;
use comun_clinicas::ejecutar;
use lima_aguila_nucleo::{buscar_vivo, Catalogo, Datos, SesionViva};
use lima_contratos::Evento;

#[tokio::test]
async fn destino_sin_camas_deriva_cumple_original_con_e9_real() {
    ejecutar("destino_sin_camas_deriva", false).await;
}
#[tokio::test]
async fn cuatro_ambulancias_abre_y_conserva_tipo_fisico_tras_si() {
    ejecutar("cuatro_ambulancias_cuatro_emergencias", true).await;
}

#[tokio::test]
async fn sin_si_no_hay_asignaciones_aunque_existan_camas() {
    let d = Datos::incluidos().unwrap();
    let e = buscar_vivo(
        &Catalogo::incluido().unwrap(),
        "cuatro_ambulancias_cuatro_emergencias",
    )
    .unwrap();
    let mut s = SesionViva::nueva(e, &d).await.unwrap();
    let id = s.id().to_owned();
    s.avanzar(&id, 120.0).await.unwrap();
    assert!(s
        .registro()
        .iter()
        .any(|m| matches!(m.evento, Evento::PlanPropuesto { .. })));
    assert!(!s
        .registro()
        .iter()
        .any(|m| matches!(m.evento, Evento::UnidadAsignada { .. })));
    s.cerrar().await.unwrap();
}

#[tokio::test]
async fn configuracion_clinica_invalida_se_rechaza_antes_del_ejecutor() {
    let d = Datos::incluidos().unwrap();
    let base = Catalogo::incluido()
        .unwrap()
        .buscar("destino_sin_camas_deriva")
        .unwrap()
        .clone();
    for caso in 0..6 {
        let mut e = base.clone();
        match caso {
            0 => e.clinicas.push(e.clinicas[0].clone()),
            1 => e.clinicas[0].id = "NO-EXISTE".into(),
            2 => e.clinicas[0].derivar_a = Some("NO-EXISTE".into()),
            3 => e.clinicas[0].derivar_a = Some(e.clinicas[0].id.clone()),
            4 => e.clinicas[0].id = " ".into(),
            _ => e.clinicas[0].derivar_a = Some(" ".into()),
        }
        assert!(SesionViva::nueva(e, &d).await.is_err(), "caso {caso}");
    }
}

#[tokio::test]
async fn derivar_a_no_fuerza_destino_si_el_origen_tiene_cupo() {
    let d = Datos::incluidos().unwrap();
    let mut e = Catalogo::incluido()
        .unwrap()
        .buscar("destino_sin_camas_deriva")
        .unwrap()
        .clone();
    e.clinicas[0].libres.uci = 1;
    let mut s = SesionViva::nueva(e, &d).await.unwrap();
    let id = s.id().to_owned();
    s.avanzar(&id, 40.0).await.unwrap();
    assert!(!s
        .registro()
        .iter()
        .any(|m| matches!(m.evento, Evento::Derivacion { .. })));
    let reservas: Vec<_> = s
        .registro()
        .iter()
        .filter_map(|m| match &m.evento {
            Evento::CamaReservada { clinica, .. } => Some(clinica.0.as_str()),
            _ => None,
        })
        .collect();
    assert_eq!(reservas, ["CLI-03"]);
    s.cerrar().await.unwrap();
}

#[tokio::test]
async fn red_llena_no_inventa_cama_en_el_enlace_de_derivacion() {
    let d = Datos::incluidos().unwrap();
    let mut e = Catalogo::incluido()
        .unwrap()
        .buscar("destino_sin_camas_deriva")
        .unwrap()
        .clone();
    for c in &d.mapa_escenarios.clinicas {
        if let Some(config) = e.clinicas.iter_mut().find(|config| config.id == c.id.0) {
            config.libres = Default::default();
        } else {
            e.clinicas.push(lima_simulador::ConfigClinica {
                id: c.id.0.clone(),
                libres: Default::default(),
                derivar_a: None,
            });
        }
    }
    let mut s = SesionViva::nueva(e, &d).await.unwrap();
    let id = s.id().to_owned();
    s.avanzar(&id, 120.0).await.unwrap();
    assert!(s
        .registro()
        .iter()
        .any(|m| matches!(m.evento, Evento::CamasDisponibles { .. })));
    assert!(!s.registro().iter().any(|m| matches!(
        m.evento,
        Evento::CamaReservada { .. } | Evento::Derivacion { .. }
    )));
    s.cerrar().await.unwrap();
}
