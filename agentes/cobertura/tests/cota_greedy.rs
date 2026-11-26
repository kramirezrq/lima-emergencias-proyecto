mod comun;
mod oraculo;
use comun::*;

fn instancia(n: u32, semilla: u64) -> lima_contratos::MapaDeLima {
    let mut mapa = mapa(n);
    let mut estado = semilla + 1;
    for de in 0..n {
        for a in de + 2..n {
            estado = estado.wrapping_mul(6364136223846793005).wrapping_add(1);
            if estado & 3 == 0 {
                mapa.aristas.push(arista(100 + de * n + a, de, a, 20.0 + (estado % 300) as f64));
            }
        }
    }
    mapa
}

#[test]
fn cota_contra_fuerza_bruta_en_225_instancias_de_hasta_quince_zonas() {
    let mut casos = 0;
    let mut razon_max = 0.0_f64;
    for n in 1..=15 {
        for semilla in 0..3 {
            let mapa = instancia(n, semilla);
            for tiempo in [0.0, 10.0, 25.0, 50.0, 200.0] {
                let plan = planificador(&mapa).planificar(&mapa.zonas, &flota(n), tiempo).unwrap();
                let optimo = oraculo::optimo(&oraculo::conjuntos(&mapa, tiempo), n as usize);
                assert!(plan.sin_cubrir.is_empty(), "n={n} semilla={semilla} t={tiempo}");
                assert_eq!(plan.cubiertas.len(), n as usize);
                assert!(plan.patrullas.len() as f64 <= ((n as f64).ln() + 1.0) * optimo as f64 + 1e-9);
                razon_max = razon_max.max(plan.patrullas.len() as f64 / optimo as f64);
                casos += 1;
            }
        }
    }
    assert_eq!(casos, 225);
    eprintln!("FUERZA_BRUTA casos={casos} zonas_max=15 candidatos_max=15 razon_max={razon_max}");
}

#[test]
fn cero_segundos_exige_un_punto_por_zona_y_tiempo_amplio_solo_uno() {
    let mapa = mapa(5);
    let p = planificador(&mapa);
    assert_eq!(p.planificar(&mapa.zonas, &flota(5), 0.0).unwrap().patrullas.len(), 5);
    assert_eq!(p.planificar(&mapa.zonas, &flota(5), 100.0).unwrap().patrullas.len(), 1);
}
