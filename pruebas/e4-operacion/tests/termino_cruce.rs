mod comun;
use agente_consenso::{Consenso, FallaDeRed, FallaProgramada};
use agente_serenazgo::{Serenazgo, Territorio, Vecino};
use comun::*;
use lima_contratos::*;
fn consulta(s: &mut Serenazgo, c: &mut Consenso, ctx: &Contexto, id: &str) -> Mensaje {
    let reporte =
        mensaje(ctx.ahora_s, Evento::IncidenteReportado { incidente: incidente(id, 4, "San Borja", 2) });
    let solicitud =
        s.manejar(&reporte, ctx).into_iter().find(|e| matches!(e, Evento::SolicitudCruce { .. })).unwrap();
    c.manejar(&reporte, ctx);
    let acuerdo = c
        .manejar(&Mensaje { t: ctx.ahora_s, origen: "serenazgo".into(), evento: solicitud }, ctx)
        .into_iter()
        .find(|e| matches!(e, Evento::CruceAcordado { .. }))
        .unwrap();
    Mensaje { t: ctx.ahora_s, origen: c.id().0, evento: acuerdo }
}
#[test]
fn acuerdo_confirmado_del_termino_anterior_no_se_pierde_al_cambiar_lider() {
    let (mapa, doctrina) = (mapa(), doctrina());
    let ctx = Contexto { mapa: &mapa, doctrina: &doctrina, ahora_s: 1.0 };
    let flota = vec![unidad("SER-A", 0), unidad("SER-Z", 1)];
    let mut s =
        Serenazgo::con_flota(Territorio::nuevo("Surco", [NodoId(0), NodoId(1)]).unwrap(), flota.clone())
            .con_vecinos(
                "Lima",
                vec![Vecino::nuevo(
                    "Lima",
                    Territorio::nuevo("San Borja", [NodoId(2), NodoId(3), NodoId(4)]).unwrap(),
                )
                .unwrap()],
            )
            .unwrap();
    let mut c = Consenso::nuevo(5, 42)
        .con_flota(flota)
        .con_fallas(vec![FallaProgramada { t_s: 10.0, falla: FallaDeRed::CaeLider }]);
    let viejo = consulta(&mut s, &mut c, &ctx, "I-1");
    let nuevo_ctx = Contexto { ahora_s: 20.0, ..ctx };
    let nuevo = consulta(&mut s, &mut c, &nuevo_ctx, "I-2");
    let termino =
        |m: &Mensaje| if let Evento::CruceAcordado { termino, .. } = m.evento { termino } else { 0 };
    assert!(termino(&nuevo) > termino(&viejo));
    s.manejar(&nuevo, &nuevo_ctx);
    assert!(s.ocupada(&UnidadId::nuevo("SER-A")));
    println!("TERMINO_VIEJO={} TERMINO_NUEVO={}", termino(&viejo), termino(&nuevo));
    let salida = s.manejar(&viejo, &nuevo_ctx);
    assert!(
        salida.iter().any(|e| matches!(e, Evento::PatrullaAsignada { .. })),
        "un acuerdo confirmado no caduca sólo por observar otro término"
    );
    assert!(s.ocupada(&UnidadId::nuevo("SER-Z")));
}
