use agente_triaje::{mochila::aproximar, ErrorDeTriajeAproximado, Estimacion};
use lima_contratos::IncidenteId;
fn caso(id: &str, costo: u64, valor: u64) -> Estimacion {
    Estimacion { id: IncidenteId::nuevo(id), costo, valor }
}
fn optimo(casos: &[Estimacion], presupuesto: u64) -> u128 {
    let mut mejor = 0;
    for mask in 0..(1usize << casos.len()) {
        let mut costo = 0u128;
        let mut valor = 0u128;
        for (n, c) in casos.iter().enumerate() {
            if mask & (1 << n) != 0 {
                costo += u128::from(c.costo);
                valor += u128::from(c.valor);
            }
        }
        if costo <= u128::from(presupuesto) {
            mejor = mejor.max(valor);
        }
    }
    mejor
}
#[test]
fn mil_instancias_con_oraculo_independiente_hasta_diez_casos() {
    let mut estado = 7654321u64;
    let mut minimo = 1.0f64;
    for n in 0..1000 {
        let mut next = || {
            estado = estado.wrapping_mul(6364136223846793005).wrapping_add(1);
            estado >> 32
        };
        let casos: Vec<_> =
            (0..=n % 10).map(|i| caso(&format!("I-{i}"), 1 + next() % 100, 1 + next() % 10000)).collect();
        let presupuesto = next() % 301;
        let copia = casos.clone();
        let plan = aproximar(&casos, presupuesto).unwrap();
        let opt = optimo(&casos, presupuesto);
        assert!(plan.valor * 2 >= opt, "{n}: {} vs {opt}", plan.valor);
        assert!(plan.costo <= presupuesto);
        assert_eq!(casos, copia);
        let valor: u128 = plan
            .seleccionados
            .iter()
            .map(|id| u128::from(casos.iter().find(|c| c.id == *id).unwrap().valor))
            .sum();
        assert_eq!(valor, plan.valor);
        if opt > 0 {
            minimo = minimo.min(plan.valor as f64 / opt as f64);
        }
    }
    println!("MOCHILA_INSTANCIAS=1000 N_MAX=10 MIN_VALOR_SOBRE_OPT={minimo}");
    assert!(minimo >= 0.5);
}
#[test]
fn el_mejor_individual_es_necesario_para_la_garantia() {
    let casos = [caso("pequeno", 1, 2), caso("grande", 100, 199)];
    let plan = aproximar(&casos, 100).unwrap();
    assert_eq!(plan.valor, 199);
    assert_eq!(plan.seleccionados, vec![IncidenteId::nuevo("grande")]);
}
#[test]
fn vacio_presupuesto_cero_fuera_de_presupuesto_y_densidades_enormes() {
    assert_eq!(aproximar(&[], 5).unwrap().valor, 0);
    assert!(aproximar(&[caso("a", 1, 2)], 0).unwrap().seleccionados.is_empty());
    assert!(aproximar(&[caso("a", 6, 2)], 5).unwrap().seleccionados.is_empty());
    let plan =
        aproximar(&[caso("a", u64::MAX, u64::MAX), caso("b", u64::MAX - 1, u64::MAX - 1)], u64::MAX).unwrap();
    assert_eq!(plan.valor, u128::from(u64::MAX));
    assert_eq!(plan.costo, u64::MAX);
}
#[test]
fn entradas_invalidas_duplicadas_y_orden_de_entrada() {
    for c in [caso("a", 0, 1), caso("a", 1, 0), caso("", 1, 1)] {
        assert!(aproximar(&[c], 100).is_err());
    }
    assert!(aproximar(&[caso("a", 1, 1), caso("a", 2, 2)], 100).is_err());
    let demasiados: Vec<_> = (0..4097).map(|i| caso(&i.to_string(), 1, 1)).collect();
    assert_eq!(aproximar(&demasiados, 100), Err(ErrorDeTriajeAproximado::Demasiados));
    let mut c = vec![caso("b", 2, 3), caso("a", 1, 2)];
    let antes = aproximar(&c, 2).unwrap();
    c.reverse();
    assert_eq!(antes, aproximar(&c, 2).unwrap());
}
