mod comun;
use comun::*;
use lima_contratos::*;
#[test]
fn en_escena_sigue_reportando_sin_liberar_reserva() {
    let (mapa, doctrina) = (mapa(), doctrina());
    let mut s = agente();
    let ctx = Contexto {
        mapa: &mapa,
        doctrina: &doctrina,
        ahora_s: 0.0,
    };
    s.manejar(&reporte("I", 2), &ctx);
    s.manejar(&orden(0.0, "I"), &ctx);
    let unidad = UnidadId::nuevo("SER-1");
    let llegada = s.al_tick(&Contexto {
        ahora_s: 120.0,
        ..ctx
    });
    assert!(llegada.iter().any(|e| matches!(
        e,
        Evento::UnidadEn {
            nodo: NodoId(2),
            restante_m: 0.0,
            ..
        }
    )));
    for t in [135.0, 150.0, 165.0, 180.0] {
        let salida = s.al_tick(&Contexto { ahora_s: t, ..ctx });
        assert!(
            salida.iter().any(|e| matches!(
                e,
                Evento::UnidadEn {
                    nodo: NodoId(2),
                    restante_m: 0.0,
                    ..
                }
            )),
            "latido ausente a {t}"
        );
        assert!(s.ocupada(&unidad));
        assert!(s
            .al_tick(&Contexto {
                ahora_s: t + 1.0,
                ..ctx
            })
            .is_empty());
    }
}

#[test]
fn libre_tras_finalizar_tambien_mantiene_posicion() {
    let (mapa, doctrina) = (mapa(), doctrina());
    let mut s = agente();
    let ctx = Contexto { mapa: &mapa, doctrina: &doctrina, ahora_s: 0.0 };
    s.manejar(&reporte("I", 2), &ctx);
    s.manejar(&orden(0.0, "I"), &ctx);
    s.al_tick(&Contexto { ahora_s: 120.0, ..ctx });
    assert!(s.finalizar_atencion(&UnidadId::nuevo("SER-1"), &IncidenteId::nuevo("I")));
    for t in [135.0, 150.0, 165.0, 180.0] {
        let salida = s.al_tick(&Contexto { ahora_s: t, ..ctx });
        assert_eq!(salida.len(), 1);
        assert!(matches!(salida[0], Evento::UnidadEn { nodo: NodoId(2), restante_m: 0.0, .. }));
        assert!(!s.ocupada(&UnidadId::nuevo("SER-1")));
    }
}
