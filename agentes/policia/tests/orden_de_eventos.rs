//! Eventos duplicados, desordenados o que llegan en un momento incómodo, con los contratos actuales.
mod comun;
use agente_policia::Policia;
use comun::{asignada, cerrada, mapa, patrulla, reabierta, robo, Banco};
use lima_contratos::{Contexto, Evento, IncidenteId, Mensaje, UnidadId};

fn banco() -> Banco {
    Banco::nuevo(mapa(), Policia::con_patrullas(&[patrulla("PAT-01", 9)]))
}

/// Entrega un evento con un `t` distinto del instante en que se procesa (llegada tardía).
fn enviar_con_t(banco: &mut Banco, t_evento: f64, ahora_s: f64, evento: Evento) {
    let ctx = Contexto { ahora_s, mapa: &banco.mapa, doctrina: &banco.doctrina };
    lima_contratos::Agente::manejar(
        &mut banco.agente,
        &Mensaje { t: t_evento, origen: "replica".into(), evento },
        &ctx,
    );
}

fn pendientes(banco: &Banco, t: f64) -> Vec<u32> {
    banco.agente.patrulla("PAT-01").unwrap().aristas_pendientes(t).iter().map(|a| a.0).collect()
}

#[test]
fn una_asignacion_que_llega_antes_que_su_incidente_se_cumple_al_llegar_el_incidente() {
    let mut b = banco();
    b.enviar(0.0, asignada("PAT-01", "INC-1"));
    assert!(b.agente.patrulla("PAT-01").unwrap().mision().is_none(), "todavía no sabe adónde ir");
    b.enviar(2.0, robo("INC-1", 11));
    assert_eq!(pendientes(&b, 2.0), vec![7, 8]);
    assert_eq!(b.posicion(75.0, "PAT-01"), (11, 0.0));
}

#[test]
fn si_la_reasignan_antes_de_que_llegue_el_primer_incidente_vale_la_ultima_asignacion() {
    let mut b = banco();
    b.enviar(0.0, robo("INC-2", 8));
    b.enviar(1.0, asignada("PAT-01", "INC-1")); // INC-1 aún no se reportó
    b.enviar(2.0, asignada("PAT-01", "INC-2"));
    b.enviar(3.0, robo("INC-1", 11)); // llega tarde: no debe robarle la patrulla a INC-2
    assert_eq!(b.agente.patrulla("PAT-01").unwrap().mision().unwrap().incidente, IncidenteId::nuevo("INC-2"));
}

#[test]
fn una_reapertura_que_llega_antes_que_su_cierre_no_rompe_nada_y_gana_el_ultimo() {
    let mut b = banco();
    b.enviar(0.0, robo("INC-1", 11));
    b.enviar(0.0, asignada("PAT-01", "INC-1"));
    b.enviar(5.0, reabierta(8)); // nunca estuvo cerrada: no cambia la ruta
    assert_eq!(pendientes(&b, 5.0), vec![7, 8]);
    b.enviar(6.0, cerrada(8));
    assert_eq!(pendientes(&b, 6.0), vec![7, 15, 5, 16]);
}

#[test]
fn un_evento_de_calle_con_t_anterior_al_ultimo_aplicado_se_descarta() {
    let mut b = banco();
    b.enviar(0.0, robo("INC-1", 11));
    b.enviar(0.0, asignada("PAT-01", "INC-1"));
    enviar_con_t(&mut b, 20.0, 20.0, cerrada(8));
    enviar_con_t(&mut b, 50.0, 50.0, reabierta(8));
    enviar_con_t(&mut b, 20.0, 51.0, cerrada(8)); // copia vieja del cierre que llega tarde
    assert!(!b.agente.transito().esta_cerrada(lima_contratos::AristaId(8)), "la reapertura es más reciente");
    enviar_con_t(&mut b, 60.0, 60.0, cerrada(8)); // un cierre nuevo sí se aplica
    assert!(b.agente.transito().esta_cerrada(lima_contratos::AristaId(8)));
}

#[test]
fn si_el_destino_queda_aislado_con_la_patrulla_en_camino_termina_el_tramo_y_espera() {
    let mut b = banco();
    b.enviar(0.0, robo("INC-1", 11));
    b.enviar(0.0, asignada("PAT-01", "INC-1"));
    b.enviar(10.0, cerrada(8));
    b.enviar(10.0, cerrada(16));
    assert_eq!(b.agente.sin_acceso(), vec![(UnidadId::nuevo("PAT-01"), IncidenteId::nuevo("INC-1"))]);
    assert_eq!(pendientes(&b, 10.0), vec![7], "solo le queda terminar la calle abierta que recorre");
    for k in 7..200 {
        let (nodo, restante_m) = b.posicion(f64::from(k) * 5.0, "PAT-01");
        assert_eq!((nodo, restante_m), (10, 380.0), "espera en el nodo 10 sin avanzar ni colgarse");
    }
    b.enviar(1000.0, reabierta(16));
    assert!(b.agente.sin_acceso().is_empty());
    assert_eq!(pendientes(&b, 1000.0), vec![15, 5, 16]);
}

#[test]
fn sin_acceso_solo_lista_patrullas_con_mision() {
    let mut b = banco();
    b.enviar(0.0, cerrada(8));
    b.enviar(0.0, cerrada(16));
    assert!(b.agente.sin_acceso().is_empty(), "sin misión no hay destino inalcanzable");
    b.enviar(1.0, robo("INC-1", 11));
    b.enviar(1.0, asignada("PAT-01", "INC-1"));
    assert_eq!(b.agente.sin_acceso().len(), 1);
}
