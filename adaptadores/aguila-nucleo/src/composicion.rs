//! Raíz de composición: agentes de producto, nunca autoaprobador ni fallback a falsos.
use crate::ErrorDeAguila;
use lima_contratos::*;
use lima_simulador::Escenario;

pub(crate) const SOPORTADOS: &[&str] = &[
    "ambulancia",
    "bomberos",
    "policia",
    "clinicas",
    "despachador",
    "triaje",
    "enlace-de-campo",
    "comandante",
    "infraestructura",
];

pub(crate) fn comprobar(e: &Escenario) -> Result<(), ErrorDeAguila> {
    crate::clinicas_vivas::comprobar(e)?;
    if e.requiere.iter().any(|r| !SOPORTADOS.contains(&r.as_str()))
        || e.unidades.iter().any(|u| {
            !matches!(
                u.tipo,
                TipoUnidad::Ambulancia | TipoUnidad::Bomberos | TipoUnidad::Policia
            )
        })
        || e.fallas.iter().any(|f| {
            f.tipo != "silencio_gps"
                || !f.t.is_finite()
                || f.t < 0.0
                || f.hasta_s.is_some_and(|fin| !fin.is_finite() || fin <= f.t)
                || !e
                    .unidades
                    .iter()
                    .any(|u| Some(u.id.0.as_str()) == f.unidad.as_deref())
        })
    {
        return Err(ErrorDeAguila::ConfiguracionViva(
            "agente, falla o política sin composición real".into(),
        ));
    }
    if e.entradas.iter().any(|m| {
        matches!(
            m.evento,
            Evento::UnidadAsignada { .. }
                | Evento::PlanPropuesto { .. }
                | Evento::CamaReservada { .. }
        )
    }) {
        return Err(ErrorDeAguila::ConfiguracionViva(
            "salida de agente fabricada por el escenario".into(),
        ));
    }
    Ok(())
}

pub(crate) fn agentes(
    e: &Escenario,
    mapa: &MapaDeLima,
) -> Result<Vec<Box<dyn Agente + Send>>, ErrorDeAguila> {
    comprobar(e)?;
    let error = |e: &dyn std::fmt::Display| ErrorDeAguila::ConfiguracionViva(e.to_string());
    let mut a: Vec<Box<dyn Agente + Send>> = vec![
        Box::new(
            agente_despachador::Despachador::nuevo(e.unidades.clone()).map_err(|e| error(&e))?,
        ),
        Box::new(agente_comandante::Comandante::default()),
        Box::new(agente_infraestructura::Infraestructura::default()),
        Box::new(agente_triaje::Triaje::default()),
        Box::new(agente_enlace_de_campo::EnlaceDeCampo::default()),
        Box::new(crate::clinicas_vivas::crear(e, mapa)?),
    ];
    if e.requiere.iter().any(|r| r == "policia")
        || e.unidades.iter().any(|u| u.tipo == TipoUnidad::Policia)
    {
        a.push(Box::new(agente_policia::Policia::con_patrullas(
            &e.unidades,
        )));
    }
    for u in &e.unidades {
        if u.tipo == TipoUnidad::Ambulancia {
            a.push(Box::new(
                agente_ambulancia::Ambulancia::desde_unidad(u).con_confirmacion_manual(),
            ));
        }
    }
    let incidentes = e
        .entradas
        .iter()
        .filter_map(|m| match &m.evento {
            Evento::IncidenteReportado { incidente } => Some(incidente.clone()),
            _ => None,
        })
        .collect();
    let flota = agente_bomberos::Bomberos::flota_disponible(e.unidades.clone(), incidentes)
        .map_err(|e| error(&e))?;
    a.extend(
        flota
            .into_iter()
            .map(|a| Box::new(a) as Box<dyn Agente + Send>),
    );
    let nombres: std::collections::BTreeSet<_> = a.iter().map(|a| a.id().0).collect();
    if nombres.len() != a.len() {
        return Err(ErrorDeAguila::ConfiguracionViva(
            "identidades de agentes duplicadas".into(),
        ));
    }
    Ok(a.into_iter()
        .map(|agente| {
            Box::new(crate::perdida_gps::PerdidaGps {
                agente,
                fallas: e.fallas.clone(),
            }) as Box<dyn Agente + Send>
        })
        .collect())
}

pub(crate) fn es_decision(e: &Evento) -> bool {
    matches!(
        e,
        Evento::PlanAprobado { .. } | Evento::PlanRechazado { .. } | Evento::PlanInvalidado { .. }
    )
}
