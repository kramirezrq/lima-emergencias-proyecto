//! Flujo de la ambulancia: herido, reserva de cama, clínica, avería y cierres de calle.
mod comun;
use agente_ambulancia::{AEstrella, Ambulancia};
use comun::*;
use lima_contratos::puertos::PlanificadorDeRuta;
use lima_contratos::*;

#[test]
fn herido_reserva_confirmacion_y_clinica() {
    let (mapa, doctrina) = mundo();
    let mut ctx = contexto(&mapa, &doctrina);
    let mut a = Ambulancia::nueva("AMB-01", NodoId(0)).con_confirmacion_manual();
    enviar(&mut a, incidente(0), &ctx);
    let orden = asignacion(r#","tipo_ambulancia":"III""#);
    enviar(&mut a, orden.clone(), &ctx);
    let salidas = a.al_tick(&ctx);
    assert!(salidas
        .iter()
        .any(|e| matches!(e, Evento::ReservaSolicitud { .. })));
    enviar(&mut a, orden, &ctx); // Un duplicado no reinicia el servicio.
    assert!(a.al_tick(&ctx).is_empty());
    let clinica = mapa.clinicas[0].clone();
    enviar(&mut a, cama("AJENO"), &ctx);
    a.confirmar_destino(clinica.id.clone());
    assert!(a.al_tick(&ctx).is_empty());
    enviar(&mut a, cama("I"), &ctx);
    a.al_tick(&ctx);
    let salidas = correr(&mut a, &mut ctx, 1000);
    assert!(llego_a(&salidas, clinica.nodo));
    assert_eq!(a.tipo_ambulancia(), Some(TipoAmbulancia::III));
}

#[test]
fn con_regulador_automatico_llega_a_la_clinica_sin_confirmar_a_mano() {
    let (mapa, doctrina) = mundo();
    let mut ctx = contexto(&mapa, &doctrina);
    let mut a = Ambulancia::nueva("AMB-01", NodoId(0));
    enviar(&mut a, incidente(0), &ctx);
    enviar(&mut a, asignacion(r#","tipo_ambulancia":"II""#), &ctx);
    a.al_tick(&ctx);
    enviar(&mut a, cama("AJENO"), &ctx); // La cama de otro incidente no cuenta.
    assert!(a.al_tick(&ctx).is_empty());
    enviar(&mut a, cama("I"), &ctx);
    let destino = mapa.clinicas[0].nodo;
    assert!(llego_a(&correr(&mut a, &mut ctx, 1000), destino));
}

#[test]
fn una_averia_se_publica_una_vez() {
    let mut a = Ambulancia::default();
    assert_eq!(a.averiar("motor".into()).len(), 1);
    assert!(a.averiar("motor".into()).is_empty());
}

#[test]
fn cierre_y_caida_de_central_no_interrumpen_el_viaje() {
    let (mapa, doctrina) = mundo();
    let mut ctx = contexto(&mapa, &doctrina);
    let mut a = Ambulancia::nueva("AMB-01", NodoId(0));
    enviar(&mut a, incidente(6), &ctx);
    enviar(&mut a, asignacion(r#","tipo_ambulancia":"II""#), &ctx);
    let cierre = r#"{"ev":"CalleCerrada","arista":0,"motivo":"prueba","emisor":"MML","latencia_s":0,"confiabilidad":1}"#;
    enviar(&mut a, evento(cierre), &ctx);
    let tiempo = AEstrella.ruta(&mapa, NodoId(0), NodoId(6)).unwrap().costo_s;
    let mut llegada = None;
    // La central deja de enviar órdenes, pero el reloj local sigue funcionando.
    for tick in 0..=300 {
        ctx.ahora_s = tick as f64 * 5.0;
        for e in a.al_tick(&ctx) {
            if matches!(e, Evento::ReservaSolicitud { .. }) {
                llegada = Some(ctx.ahora_s);
            }
        }
    }
    assert!(llegada.unwrap() <= tiempo + 5.0);
}
