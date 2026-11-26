mod datos_triaje;
use agente_triaje::{PriorizadorBase, Triaje};
use datos_triaje::{datos, reporte};
use lima_contratos::puertos::PriorizadorDeIncidentes;
use lima_contratos::{Agente, Contexto, Evento};
use proptest::prelude::*;
use std::collections::BTreeSet;

proptest! {
    #![proptest_config(ProptestConfig {
        cases: 128,
        rng_seed: proptest::test_runner::RngSeed::Fixed(20261117),
        ..ProptestConfig::default()
    })]

    #[test]
    fn puerto_conserva_incidentes_validos_y_no_muta_entrada(
        gravedades in prop::collection::vec(1u8..=5, 0..50)
    ) {
        let (doctrina, _) = datos();
        let cola: Vec<_> = gravedades.iter().enumerate().map(|(i, &g)| {
            let Evento::IncidenteReportado { incidente } = reporte(&format!("INC-{i}"), 0.0, g).evento
                else { unreachable!() };
            incidente
        }).collect();
        let antes = cola.clone();
        let puerto = PriorizadorBase::nuevo(&doctrina);
        let salidas = puerto.priorizar(&cola);
        prop_assert_eq!(salidas.len(), cola.len());
        prop_assert_eq!(salidas.iter().map(|(id, _)| id).collect::<BTreeSet<_>>().len(), cola.len());
        prop_assert!(salidas.iter().all(|(_, p)| p.is_finite() && (0.0..=1.0).contains(p)));
        prop_assert!(salidas.windows(2).all(|w| w[0].1 >= w[1].1));
        prop_assert_eq!(&salidas, &puerto.priorizar(&cola));
        prop_assert_eq!(cola, antes);
    }

    #[test]
    fn mismo_conjunto_da_mismo_orden_aunque_cambie_la_entrega(
        entradas in prop::collection::vec((0u16..100, 1u8..=5), 1..35)
    ) {
        let (doctrina, mapa) = datos();
        let ctx = Contexto { ahora_s: 100.0, doctrina: &doctrina, mapa: &mapa };
        let mensajes: Vec<_> = entradas.iter().enumerate().map(|(i, &(t, g))|
            reporte(&format!("INC-{i:03}"), f64::from(t), g)).collect();
        let (mut a, mut b) = (Triaje::default(), Triaje::default());
        let (mut salida_a, mut salida_b) = (Vec::new(), Vec::new());
        for m in &mensajes { salida_a = a.manejar(m, &ctx); }
        for m in mensajes.iter().rev() { salida_b = b.manejar(m, &ctx); }
        prop_assert_eq!(&salida_a, &salida_b);
        for (pos, evento) in salida_a.iter().enumerate() {
            let Evento::PrioridadIncidente { orden, .. } = evento else {
                prop_assert!(false, "E6 publicó un evento fuera de alcance");
                unreachable!()
            };
            prop_assert_eq!(*orden as usize, pos + 1);
        }
    }

    #[test]
    fn duplicado_no_cambia_prioridad_ni_antiguedad(g_original in 1u8..=5, g_repetida in 1u8..=5) {
        let (doctrina, mapa) = datos();
        let ctx = Contexto { ahora_s: 20.0, doctrina: &doctrina, mapa: &mapa };
        let (mut a, mut b) = (Triaje::default(), Triaje::default());
        let original = reporte("A", 5.0, g_original);
        a.manejar(&original, &ctx);
        b.manejar(&original, &ctx);
        prop_assert!(a.manejar(&reporte("A", 1.0, g_repetida), &ctx).is_empty());
        let nuevo = reporte("B", 10.0, 3);
        prop_assert_eq!(a.manejar(&nuevo, &ctx), b.manejar(&nuevo, &ctx));
    }
}
