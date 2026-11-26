use super::*;
use lima_contratos::NodoId;
fn candidato(nodo: usize, mask: u32, n: usize, unidades: usize) -> Candidato {
    Candidato {
        nodo: NodoId(nodo as u32),
        distrito: "sector".into(),
        zonas: (0..n).filter(|z| mask & (1 << z) != 0).map(|z| z as u32).collect(),
        accesos: (0..unidades).map(|u| (UnidadId::nuevo(&format!("P{u}")), u as f64)).collect(),
    }
}
#[test]
fn rescate_coincide_con_oraculo_de_subconjuntos_con_capacidad_limitada() {
    let mut seed = 749u64;
    for caso in 0..500 {
        let n = 1 + caso % 8;
        let k = 1 + caso % 9;
        let mut masks = Vec::new();
        for _ in 0..k {
            seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1);
            masks.push(((seed >> 32) as u32 & ((1 << n) - 1)).max(1));
        }
        let opt = (0u32..1 << k)
            .filter(|s| (0..k).filter(|i| s & (1 << i) != 0).fold(0, |m, i| m | masks[i]) == (1 << n) - 1)
            .map(u32::count_ones)
            .min();
        let unidades = 1 + caso % 5;
        let cs: Vec<_> = masks.iter().enumerate().map(|(i, &m)| candidato(i, m, n, unidades)).collect();
        let universo = (0..n as u32).collect();
        let plan = rescatar(&cs, &universo);
        assert_eq!(plan.is_some(), opt.is_some_and(|o| o as usize <= unidades), "caso{caso}");
        if let Some(p) = plan {
            assert_eq!(p.patrullas.len(), opt.unwrap() as usize);
            assert!(p.sin_cubrir.is_empty());
            let ids: BTreeSet<_> = p.patrullas.iter().map(|p| &p.unidad).collect();
            assert_eq!(ids.len(), p.patrullas.len());
            let cubiertas: BTreeSet<_> =
                p.patrullas.iter().flat_map(|p| cs[p.nodo.0 as usize].zonas.iter().copied()).collect();
            assert_eq!(cubiertas, universo);
        }
    }
}
#[test]
fn quince_zonas_no_sobrepasa_la_capacidad_ni_confunde_presupuesto() {
    let cs: Vec<_> = (0..15).map(|n| candidato(n, 1 << n, 15, 15)).collect();
    let p = rescatar(&cs, &(0..15).collect()).unwrap();
    assert_eq!(p.patrullas.len(), 15);
    let insuficientes: Vec<_> = (0..15).map(|n| candidato(n, 1 << n, 15, 14)).collect();
    assert!(rescatar(&insuficientes, &(0..15).collect()).is_none());
    assert!(rescatar(&cs, &(0..16).collect()).is_none());
}
#[test]
fn componentes_sin_fronteras_inferidas_y_accesos_no_equivalentes_se_rechazan() {
    let mut a = candidato(0, 1, 2, 1);
    let mut b = candidato(1, 2, 2, 2);
    assert!(rescatar(&[a, b], &(0..2).collect()).is_none());
    a = candidato(0, 1, 2, 1);
    b = candidato(1, 2, 2, 0);
    b.accesos.insert(UnidadId::nuevo("otra"), 0.0);
    assert_eq!(rescatar(&[a, b], &(0..2).collect()).unwrap().patrullas.len(), 2);
}
