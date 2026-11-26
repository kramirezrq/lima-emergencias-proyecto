//! Criterios de aceptación de docs/agentes/E3-policia.md y casos de robustez del agente.
mod comun;
use agente_policia::{ErrorDeTransito, Policia};
use comun::{asignada, cerrada, mapa, mapa_con_atajo, patrulla, reabierta, robo, Banco};
use lima_contratos::puertos::PlanificadorDeRuta;
use lima_contratos::{AristaId, Contexto, Evento, NodoId, TipoUnidad};

/// PAT-01 en el nodo 9 con un robo reportado en el hospital (nodo 11). Ruta normal: 9-10-11.
fn banco() -> Banco {
    let mut banco = Banco::nuevo(mapa(), Policia::con_patrullas(&[patrulla("PAT-01", 9)]));
    assert!(banco.enviar(0.0, robo("INC-1", 11)).is_empty());
    banco
}

fn pendientes(banco: &Banco, t: f64) -> Vec<u32> {
    banco.agente.patrulla("PAT-01").unwrap().aristas_pendientes(t).iter().map(|a| a.0).collect()
}

#[test]
fn la_patrulla_asignada_llega_a_tiempo_y_reporta_cada_tick() {
    let mut banco = banco();
    assert_eq!(banco.posicion(0.0, "PAT-01"), (9, 0.0), "sin misión reporta su base");
    banco.enviar(0.0, asignada("PAT-01", "INC-1"));
    assert_eq!(pendientes(&banco, 0.0), vec![7, 8]);
    let viaje_s = 760.0 / (40.0 / 3.6); // 68,4 s
    let mut anterior = f64::INFINITY;
    for k in 1..=14 {
        let t = f64::from(k) * 5.0;
        let (nodo, restante_m) = banco.posicion(t, "PAT-01");
        assert!(restante_m <= anterior, "el restante nunca crece");
        assert_eq!(nodo == 11 && restante_m == 0.0, t >= viaje_s, "llega en el primer tick tras {viaje_s} s (t = {t})");
        anterior = restante_m;
    }
    assert!(banco.agente.patrulla("PAT-01").unwrap().mision().is_none(), "al llegar queda libre");
}

#[test]
fn se_desvia_cuando_se_cierra_una_calle_que_le_falta_recorrer() {
    let mut banco = banco();
    banco.enviar(15.0, asignada("PAT-01", "INC-1"));
    banco.enviar(20.0, cerrada(8));
    assert_eq!(pendientes(&banco, 20.0), vec![7, 15, 5, 16], "termina la 7 y rodea por Benavides");
    let visitados: Vec<u32> = (4..=30).map(|k| banco.posicion(f64::from(k) * 5.0, "PAT-01").0).collect();
    assert!(visitados.contains(&6) && visitados.contains(&7) && visitados.last() == Some(&11), "{visitados:?}");
}

#[test]
fn si_cierran_la_calle_que_esta_recorriendo_vuelve_y_toma_otra() {
    let mut banco = banco();
    banco.enviar(0.0, asignada("PAT-01", "INC-1"));
    banco.enviar(20.0, cerrada(7));
    assert!(!pendientes(&banco, 20.0).contains(&7));
    assert_eq!(banco.posicion(20.0, "PAT-01").0, 9);
    assert_eq!(banco.posicion(55.0, "PAT-01").0, 5, "rodea por Caminos del Inca");
}

#[test]
fn destino_inalcanzable_no_cuelga_al_agente_y_la_reapertura_lo_destraba() {
    let mut banco = banco();
    banco.enviar(5.0, cerrada(8));
    banco.enviar(5.0, cerrada(16));
    banco.enviar(15.0, asignada("PAT-01", "INC-1"));
    let pat = |b: &Banco| {
        (b.agente.patrulla("PAT-01").unwrap().sin_acceso(), b.agente.patrulla("PAT-01").unwrap().mision().is_some())
    };
    assert_eq!(pat(&banco), (true, true), "sin acceso, pero conserva la misión");
    for k in 4..500 {
        let eventos = banco.tick(f64::from(k) * 5.0);
        let esperado = Evento::UnidadEn { unidad: patrulla("PAT-01", 9).id, nodo: NodoId(9), restante_m: 760.0 };
        assert_eq!(eventos, vec![esperado], "espera en su sitio y no se declara averiada");
    }
    // El resto del sistema sigue: otro incidente alcanzable se atiende... y se vuelve al primero.
    banco.enviar(2500.0, reabierta(8));
    assert_eq!(pat(&banco), (false, true));
    assert_eq!(pendientes(&banco, 2500.0), vec![7, 8]);
    assert_eq!(banco.posicion(2570.0, "PAT-01"), (11, 0.0));
}

#[test]
fn lo_que_no_le_corresponde_o_no_existe_se_ignora_sin_romper_nada() {
    let mut banco = banco();
    banco.enviar(1.0, asignada("AMB-01", "INC-1")); // unidad de otro agente
    banco.enviar(1.0, asignada("PAT-01", "INC-999")); // incidente que nadie reportó
    banco.enviar(1.0, robo("INC-2", 404)); // nodo que no está en el mapa
    banco.enviar(1.0, asignada("PAT-01", "INC-2"));
    banco.enviar(1.0, cerrada(999)); // arista que no está en el mapa
    banco.enviar(1.0, reabierta(999));
    assert!(banco.agente.patrulla("PAT-01").unwrap().mision().is_none());
    assert_eq!(banco.posicion(5.0, "PAT-01"), (9, 0.0));
    banco.enviar(5.0, asignada("PAT-01", "INC-1"));
    assert_eq!(banco.posicion(75.0, "PAT-01"), (11, 0.0), "después de todo eso sigue operando");
}

#[test]
fn los_eventos_repetidos_no_cambian_el_viaje() {
    let (mut una_vez, mut repetido) = (banco(), banco());
    for (b, veces) in [(&mut una_vez, 1), (&mut repetido, 3)] {
        (0..veces).for_each(|_| drop(b.enviar(15.0, asignada("PAT-01", "INC-1"))));
        (0..veces).for_each(|k| drop(b.enviar(20.0 + f64::from(k), cerrada(8))));
        (0..veces).for_each(|k| drop(b.enviar(80.0 + f64::from(k), reabierta(8))));
        (0..veces).for_each(|_| drop(b.enviar(90.0, asignada("PAT-01", "INC-1"))));
    }
    for k in 0..40 {
        let t = f64::from(k) * 5.0;
        assert_eq!(una_vez.tick(t), repetido.tick(t), "t = {t}");
    }
}

#[test]
fn una_reapertura_que_acorta_el_camino_cambia_la_ruta() {
    let mut banco = Banco::nuevo(mapa_con_atajo(), Policia::con_patrullas(&[patrulla("PAT-01", 0)]));
    banco.enviar(0.0, robo("INC-1", 3));
    banco.enviar(0.0, cerrada(3));
    banco.enviar(0.0, asignada("PAT-01", "INC-1"));
    assert_eq!(pendientes(&banco, 0.0), vec![0, 1, 2], "con el atajo cerrado va por el rodeo: 134 s");
    banco.enviar(10.0, reabierta(3));
    assert_eq!(pendientes(&banco, 10.0), vec![0, 3], "con el atajo abierto llega a los 88 s");
    assert_eq!(banco.posicion(85.0, "PAT-01").0, 1);
    assert_eq!(banco.posicion(90.0, "PAT-01"), (3, 0.0));
}

#[test]
fn un_recargo_de_peso_recalcula_la_ruta_y_un_factor_invalido_se_rechaza() {
    let mut banco = banco();
    banco.enviar(0.0, asignada("PAT-01", "INC-1"));
    banco.ajustar_peso(10.0, 8, 10.0); // la arista 8 inundada: 342 s en vez de 34,2
    assert_eq!(pendientes(&banco, 10.0), vec![7, 15, 5, 16], "evita la calle lenta sin que esté cerrada");
    banco.ajustar_peso(12.0, 8, 1.0); // baja el agua: vuelve el peso original y la ruta directa
    assert_eq!(pendientes(&banco, 12.0), vec![7, 8]);
    let ctx = Contexto { ahora_s: 13.0, mapa: &banco.mapa, doctrina: &banco.doctrina };
    for invalido in [0.5, -1.0, f64::NAN, f64::INFINITY] {
        assert!(matches!(
            banco.agente.ajustar_peso(AristaId(8), invalido, &ctx),
            Err(ErrorDeTransito::FactorInvalido(_))
        ));
    }
    assert_eq!(banco.agente.transito().factor(AristaId(8)), 1.0);
}

#[test]
fn la_averia_programada_se_publica_una_vez_y_detiene_a_la_patrulla() {
    let patrullas = [patrulla("PAT-01", 9), patrulla("PAT-02", 0)];
    let agente = Policia::con_patrullas(&patrullas).con_averia("PAT-01", 30.0, "falla mecánica");
    let mut banco = Banco::nuevo(mapa(), agente);
    banco.enviar(0.0, robo("INC-1", 11));
    banco.enviar(0.0, asignada("PAT-01", "INC-1"));
    assert!(banco.tick(25.0).iter().all(|e| !matches!(e, Evento::UnidadAveriada { .. })));
    let averias = |eventos: &[Evento]| eventos.iter().filter(|e| matches!(e, Evento::UnidadAveriada { .. })).count();
    assert_eq!(averias(&banco.tick(30.0)), 1);
    banco.enviar(31.0, asignada("PAT-01", "INC-1")); // averiada: ya no acepta misiones
    for k in 7..40 {
        let eventos = banco.tick(f64::from(k) * 5.0);
        assert_eq!((averias(&eventos), eventos.len()), (0, 2), "sin repetir la avería; las dos siguen reportando");
    }
    assert_eq!(banco.posicion(300.0, "PAT-01"), (9, 0.0), "se quedó donde se averió");
    banco.enviar(300.0, asignada("PAT-02", "INC-1"));
    assert!(banco.agente.patrulla("PAT-02").unwrap().mision().is_some(), "la otra patrulla sí puede ir");
}

#[test]
fn en_un_robo_la_pnp_conduce_sin_esperar_al_serenazgo() {
    let mut banco = banco();
    let Evento::IncidenteReportado { incidente } = robo("INC-1", 11) else { unreachable!() };
    let demanda = banco.doctrina.demanda_para(&incidente);
    let opcional = banco.doctrina.incidentes[&incidente.tipo].opcional.clone().unwrap_or_default();
    assert_eq!(demanda.get(&TipoUnidad::Policia), Some(&1), "la doctrina exige una patrulla en un robo");
    assert!(!demanda.contains_key(&TipoUnidad::Serenazgo) && opcional.contains_key(&TipoUnidad::Serenazgo));
    banco.enviar(0.0, asignada("PAT-01", "INC-1")); // no llegó ningún evento del serenazgo
    assert_eq!(banco.posicion(70.0, "PAT-01"), (11, 0.0));
}

#[test]
fn el_puerto_del_agente_refleja_los_cierres_que_recibio() {
    let mut banco = banco();
    let antes = banco.agente.ruta(&banco.mapa, NodoId(9), NodoId(11)).unwrap();
    banco.enviar(1.0, cerrada(8));
    let despues = banco.agente.ruta(&banco.mapa, NodoId(9), NodoId(11)).unwrap();
    assert!(despues.costo_s > antes.costo_s && despues.nodos.contains(&NodoId(7)));
    banco.enviar(2.0, cerrada(16));
    assert_eq!(banco.agente.ruta(&banco.mapa, NodoId(9), NodoId(11)), None);
}
