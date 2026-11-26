use agente_clinicas::EstadoReserva;
use lima_contratos::*;
use prueba_ambulancia_clinicas_reales::ejecutar;
fn comprobar(derivar: bool, inverso: bool) {
    let r = ejecutar(derivar, true, inverso, true);
    let cli = if derivar { "CLI-05" } else { "CLI-03" };
    let destino = if derivar { NodoId(11) } else { NodoId(8) };
    let reservas: Vec<_> = r
        .registro
        .iter()
        .filter_map(|m| match &m.evento {
            Evento::CamaReservada { clinica, incidente, .. } if incidente.0 == "INC-REAL-1" => {
                Some((m, clinica))
            }
            _ => None,
        })
        .collect();
    assert_eq!(reservas.len(), 1);
    assert_eq!(reservas[0].0.origen, "clinicas");
    assert_eq!(reservas[0].1 .0, cli);
    let pedidos: Vec<_> =
        r.registro.iter().filter(|m| matches!(m.evento, Evento::ReservaSolicitud { .. })).collect();
    assert!(!pedidos.is_empty());
    assert!(pedidos.iter().all(|m| m.origen == "AMB-01"));
    assert!(r.registro.iter().any(|m|m.t>reservas[0].0.t&&m.origen=="AMB-01"&&matches!(&m.evento,Evento::UnidadEn{unidad,nodo,restante_m:0.0}if unidad.0=="AMB-01"&&*nodo==destino)));
    let h = r.historial.lock().unwrap();
    assert!(h.iter().any(|(_, r)| r
        .as_ref()
        .is_some_and(|r| matches!(r.estado, EstadoReserva::Ocupada { .. }) && r.clinica.0 == cli)));
    assert!(h.last().unwrap().1.is_none(), "E9 debe dar el alta y liberar realmente");
    assert_eq!(r.ambulancia.lock().unwrap().tipo_ambulancia(), Some(TipoAmbulancia::III));
    let disponible = r
        .clinicas
        .lock()
        .unwrap()
        .estado()
        .unwrap()
        .red
        .get(&ClinicaId::nuevo(cli))
        .unwrap()
        .camas
        .libres()
        .uci;
    assert_eq!(disponible, 1);
    assert!(r.registro.iter().any(|m| m.t > reservas[0].0.t
        && m.origen == "clinicas"
        && matches!(&m.evento,Evento::CamasDisponibles{clinica,libres}if clinica.0==cli&&libres.uci==1)));
}
#[test]
fn control_clinica_directa_real_reserva_transporte_ingreso_alta() {
    comprobar(false, false);
}
#[test]
fn clinica_llena_deriva_y_ambulancia_llega_a_cama_real() {
    comprobar(true, false);
}
#[test]
fn sin_e9_no_existe_reserva_fabricada_ni_transporte_al_destino_derivado() {
    let r = ejecutar(true, false, false, true);
    assert!(r.registro.iter().any(|m| matches!(m.evento, Evento::ReservaSolicitud { .. })));
    assert!(!r.registro.iter().any(|m| matches!(m.evento, Evento::CamaReservada { .. })));
    assert!(!r
        .registro
        .iter()
        .any(|m| matches!(&m.evento, Evento::UnidadEn { nodo: NodoId(11), restante_m: 0.0, .. })));
}

#[test]
fn registro_inverso_no_cambia_la_reserva_real() {
    comprobar(true, true);
}
#[test]
fn sin_aprobador_no_se_inventa_asignacion_ni_reserva() {
    let r = ejecutar(true, true, false, false);
    assert!(r.registro.iter().any(|m| matches!(m.evento, Evento::PlanPropuesto { .. })));
    assert!(!r.registro.iter().any(|m| matches!(
        m.evento,
        Evento::UnidadAsignada { .. } | Evento::ReservaSolicitud { .. } | Evento::CamaReservada { .. }
    )));
}

#[test]
fn derivacion_desconocida_o_reflexiva_no_dispara_pedido_y_conocida_no_fabrica_cama() {
    use agente_ambulancia::Ambulancia;
    let m = MapaDeLima::desde_json(include_str!("../../../datos/mapa_ejemplo.json")).unwrap();
    let d = Doctrina::desde_json(include_str!("../../../datos/doctrina.json")).unwrap();
    let mut ctx = Contexto { mapa: &m, doctrina: &d, ahora_s: 0.0 };
    let mut a = Ambulancia::nueva("AMB-01", NodoId(0));
    llevar_a_espera(&mut a, &mut ctx);
    for (de, destino, esperado) in [
        ("NO-EXISTE", "CLI-05", 0),
        ("CLI-03", "NO-EXISTE", 0),
        ("CLI-03", "CLI-03", 0),
        ("CLI-03", "CLI-05", 1),
    ] {
        let mensaje = Mensaje {
            t: ctx.ahora_s,
            origen: "clinicas".into(),
            evento: Evento::Derivacion {
                de: ClinicaId::nuevo(de),
                a: ClinicaId::nuevo(destino),
                motivo: "sin cupo".into(),
            },
        };
        let salida = a.manejar(&mensaje, &ctx);
        assert_eq!(salida.len(), esperado);
        assert!(salida.iter().all(|e|matches!(e,Evento::ReservaSolicitud{incidente,unidad,..}if incidente.0=="INC-REAL-1"&&unidad.0=="AMB-01")));
    }
    assert!(a.al_tick(&ctx).is_empty(), "sin CamaReservada real no se inicia otro viaje");
}

fn llevar_a_espera(a: &mut agente_ambulancia::Ambulancia, ctx: &mut Contexto) {
    let mut incidente:Incidente=serde_json::from_str(r#"{"id":"INC-REAL-1","tipo":"medico","nodo":8,"distrito":"Surco","gravedad":5,"nivel_emergencia":1,"triaje":"I"}"#).unwrap();
    incidente.heridos = 1;
    let inicial =
        Mensaje { t: 0.0, origen: "llamada".into(), evento: Evento::IncidenteReportado { incidente } };
    a.manejar(&inicial, ctx);
    let orden = Mensaje {
        t: 0.0,
        origen: "despachador".into(),
        evento: Evento::UnidadAsignada {
            unidad: UnidadId::nuevo("AMB-01"),
            incidente: IncidenteId::nuevo("INC-REAL-1"),
            plan_id: Some(PlanId(1)),
            tipo_ambulancia: Some(TipoAmbulancia::III),
            destino: None,
        },
    };
    a.manejar(&orden, ctx);
    let mut espera = false;
    for t in 0..90 {
        ctx.ahora_s = f64::from(t);
        if a.al_tick(ctx).iter().any(|e| matches!(e, Evento::ReservaSolicitud { .. })) {
            espera = true;
            break;
        }
    }
    assert!(espera);
}
