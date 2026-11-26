mod comun;
use agente_ambulancia::Ambulancia;
use comun::*;
use lima_contratos::*;
#[test]
fn espera_cama_mantiene_latido_y_una_sola_solicitud() {
    let (mapa, doctrina) = mundo();
    let mut ctx = contexto(&mapa, &doctrina);
    let mut a = Ambulancia::nueva("AMB-01", NodoId(0));
    enviar(&mut a, incidente(6), &ctx);
    enviar(&mut a, asignacion(""), &ctx);
    let salida = correr(&mut a, &mut ctx, 40);
    assert!(llego_a(&salida, NodoId(6)));
    assert_eq!(
        salida
            .iter()
            .filter(|e| matches!(e, Evento::ReservaSolicitud { .. }))
            .count(),
        1
    );
    for t in [215.0, 230.0, 245.0, 260.0] {
        let salida = a.al_tick(&Contexto { ahora_s: t, ..ctx });
        assert_eq!(salida.len(), 1, "latido ausente o efecto adicional a {t}");
        assert!(matches!(
            salida[0],
            Evento::UnidadEn {
                nodo: NodoId(6),
                restante_m: 0.0,
                ..
            }
        ));
        assert!(a
            .al_tick(&Contexto {
                ahora_s: t + 1.0,
                ..ctx
            })
            .is_empty());
    }
    a.averiar("corte mecánico".into());
    assert!(a
        .al_tick(&Contexto {
            ahora_s: 300.0,
            ..ctx
        })
        .is_empty());
}
