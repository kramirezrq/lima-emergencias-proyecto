//! Lo que la ambulancia debe aguantar cuando el profesor la integre con los demás equipos.
mod comun;
use agente_ambulancia::Ambulancia;
use comun::*;
use lima_contratos::*;

#[test]
fn la_orden_que_llega_antes_que_el_incidente_se_atiende_despues() {
    let (mapa, doctrina) = mundo();
    let mut ctx = contexto(&mapa, &doctrina);
    let mut a = Ambulancia::nueva("AMB-01", NodoId(0));
    enviar(&mut a, asignacion(r#","tipo_ambulancia":"III""#), &ctx);
    assert!(a.al_tick(&ctx).is_empty(), "todavía no sabe a dónde ir");
    enviar(&mut a, incidente(6), &ctx);
    let salidas = correr(&mut a, &mut ctx, 40);
    assert!(salidas
        .iter()
        .any(|e| matches!(e, Evento::ReservaSolicitud { .. })));
}

#[test]
fn una_orden_sin_tipo_de_ambulancia_igual_se_atiende() {
    let (mapa, doctrina) = mundo();
    let mut ctx = contexto(&mapa, &doctrina);
    let mut a = Ambulancia::nueva("AMB-01", NodoId(0));
    enviar(&mut a, incidente(6), &ctx);
    enviar(&mut a, asignacion(""), &ctx);
    let salidas = correr(&mut a, &mut ctx, 40);
    assert!(llego_a(&salidas, NodoId(6)));
    assert_eq!(a.tipo_ambulancia(), None);
}

#[test]
fn un_plan_invalidado_no_revive_una_ambulancia_averiada() {
    let (mapa, doctrina) = mundo();
    let mut ctx = contexto(&mapa, &doctrina);
    let mut a = Ambulancia::nueva("AMB-01", NodoId(0));
    enviar(&mut a, incidente(6), &ctx);
    enviar(&mut a, asignacion(r#","plan_id":7"#), &ctx);
    a.averiar("motor".into());
    let invalidado = r#"{"ev":"PlanInvalidado","plan_id":7,"motivo":"unidad averiada"}"#;
    enviar(&mut a, evento(invalidado), &ctx);
    enviar(&mut a, asignacion(r#","plan_id":8"#), &ctx); // No debería llegar, pero no se mueve.
    assert!(correr(&mut a, &mut ctx, 40).is_empty());
}

#[test]
fn una_averia_recibida_de_otro_agente_no_se_vuelve_a_publicar() {
    let (mapa, doctrina) = mundo();
    let ctx = contexto(&mapa, &doctrina);
    let mut a = Ambulancia::nueva("AMB-01", NodoId(0));
    let aviso = r#"{"ev":"UnidadAveriada","unidad":"AMB-01","causa":"falla mecánica"}"#;
    let mensaje = Mensaje {
        t: 60.0,
        origen: "simulador".into(),
        evento: evento(aviso),
    };
    assert!(
        a.manejar(&mensaje, &ctx).is_empty(),
        "el escenario espera una sola avería"
    );
}

#[test]
fn la_flota_sale_de_las_unidades_del_escenario() {
    let texto = r#"[
        {"id":"AMB-01","tipo":"ambulancia","nodo":4,"distrito":"Surco","tipo_ambulancia":"III"},
        {"id":"PAT-01","tipo":"policia","nodo":9,"distrito":"Surco"},
        {"id":"AMB-02","tipo":"ambulancia","nodo":6,"distrito":"Surco","tipo_ambulancia":"II"}]"#;
    let unidades: Vec<Unidad> = serde_json::from_str(texto).unwrap();
    let ids: Vec<String> = Ambulancia::flota(&unidades)
        .iter()
        .map(|a| a.id().0)
        .collect();
    assert_eq!(ids, ["AMB-01", "AMB-02"]);
}

/// El ejecutor tokio del profesor corre `Box<dyn Agente + Send>`: la ambulancia debe poder viajar a otra tarea.
#[test]
fn la_ambulancia_se_puede_mover_a_otra_tarea() {
    fn es_send<T: Send>() {}
    es_send::<Ambulancia>();
    let _caja: Box<dyn Agente + Send> = Box::new(Ambulancia::default());
}
