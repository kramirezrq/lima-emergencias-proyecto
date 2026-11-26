//! Pruebas de propiedades: miles de secuencias aleatorias contra reglas que siempre deben cumplirse.
mod comun;
use agente_clinicas::{leer_cama, Clinicas, ManijaDeCamas, Politica, ESPECIALIDADES};
use comun::{libres, Banco};
use lima_contratos::{ClinicaId, Especialidad, Evento, Libres, UnidadId};
use proptest::prelude::*;
use std::collections::{BTreeMap, BTreeSet};

fn especialidad() -> impl Strategy<Value = Especialidad> {
    prop::sample::select(ESPECIALIDADES.to_vec())
}

fn capacidad() -> impl Strategy<Value = Libres> {
    (0u8..4, 0u8..4, 0u8..4).prop_map(|(u, e, g)| libres(u, e, g))
}

#[derive(Debug, Clone)]
enum Paso {
    Pedir { unidad: u8, incidente: u8, e: Especialidad, riesgo: bool },
    Llegar { unidad: u8, clinica: u8 },
    Esperar { s: u16 },
}

fn paso() -> impl Strategy<Value = Paso> {
    prop_oneof![
        4 => (0u8..5, 0u8..3, especialidad(), any::<bool>()).prop_map(|(unidad, incidente, e, riesgo)| Paso::Pedir { unidad, incidente, e, riesgo }),
        1 => (0u8..5, 0u8..2).prop_map(|(unidad, clinica)| Paso::Llegar { unidad, clinica }),
        1 => (1u16..400).prop_map(|s| Paso::Esperar { s }),
    ]
}

/// Corre los pasos y devuelve, por cada paso, lo que publicó E9.
fn correr(cli03: Libres, cli05: Libres, pasos: &[Paso], revisar: &mut dyn FnMut(&Banco)) -> Vec<Vec<Evento>> {
    let politica = Politica {
        retencion_s: 60.0,
        llegada_s: 200.0,
        estancia_uci_s: 300.0,
        estancia_emerg_s: 150.0,
        estancia_gen_s: 100.0,
    };
    let config = vec![(ClinicaId::nuevo("CLI-03"), cli03), (ClinicaId::nuevo("CLI-05"), cli05)];
    let mut banco = Banco::nuevo(Clinicas::con_camas(config).con_politica(politica));
    let mut t = 0.0;
    let mut salidas = vec![banco.tick(t)];
    for p in pasos {
        t += 1.0;
        let salida = match p {
            Paso::Pedir { unidad, incidente, e, riesgo } => {
                let esp = agente_clinicas::sigla(*e);
                banco.pedir(t, &format!("AMB-{unidad}"), &format!("INC-{incidente}"), esp, *riesgo)
            }
            Paso::Llegar { unidad, clinica } => {
                let nodo = banco.mapa.clinicas[usize::from(*clinica)].nodo;
                banco.enviar(t, Evento::UnidadEn { unidad: UnidadId(format!("AMB-{unidad}")), nodo, restante_m: 0.0 })
            }
            Paso::Esperar { s } => {
                t += f64::from(*s);
                banco.tick(t)
            }
        };
        revisar(&banco);
        salidas.push(salida);
    }
    salidas
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(300))]

    /// Modelo contra implementación: un contador simple predice siempre `libres()`.
    #[test]
    fn las_camas_cuadran_con_un_modelo_simple(cap in capacidad(), ops in prop::collection::vec((especialidad(), any::<bool>()), 0..60)) {
        let camas = ManijaDeCamas::nueva(cap);
        let mut modelo = cap;
        let mut tomadas: Vec<_> = Vec::new();
        for (e, tomar) in ops {
            if tomar {
                let real = camas.tomar(e);
                prop_assert_eq!(real.is_some(), modelo.tomar(e));
                tomadas.extend(real);
            } else if let Some(i) = tomadas.iter().position(|c| leer_cama(c).map(|x| x.0) == Some(e)) {
                camas.soltar(&tomadas.remove(i)).unwrap();
                match e { Especialidad::Uci => modelo.uci += 1, Especialidad::Emerg => modelo.emerg += 1, Especialidad::Gen => modelo.gen += 1 }
            }
            prop_assert_eq!(camas.libres(), modelo);
        }
    }

    /// Conservación: cada cama tomada pertenece a exactamente una reserva, y viceversa.
    #[test]
    fn cada_cama_tomada_tiene_una_reserva(c3 in capacidad(), c5 in capacidad(), pasos in prop::collection::vec(paso(), 0..80)) {
        let mut falla = None;
        correr(c3, c5, &pasos, &mut |banco: &Banco| {
            let estado = banco.agente.estado().unwrap();
            let mut por_reserva: BTreeSet<(String, String)> = BTreeSet::new();
            for (_, r) in estado.libro.iter() {
                if !por_reserva.insert((r.clinica.0.clone(), r.cama.0.clone())) { falla = Some(format!("cama en dos reservas: {r:?}")); }
            }
            let por_camas: BTreeSet<(String, String)> = estado.red.iter()
                .flat_map(|c| c.camas.tomadas().into_iter().map(move |cama| (c.id.0.clone(), cama.0)))
                .collect();
            if por_reserva != por_camas && falla.is_none() { falla = Some(format!("{por_reserva:?} != {por_camas:?}")); }
        });
        prop_assert!(falla.is_none(), "{:?}", falla);
    }

    /// Terminación: un mismo paciente nunca es derivado dos veces a la misma clínica.
    #[test]
    fn la_derivacion_nunca_repite_clinica(c3 in capacidad(), c5 in capacidad(), pasos in prop::collection::vec(paso(), 0..80)) {
        let salidas = correr(c3, c5, &pasos, &mut |_| {});
        let mut destinos: BTreeMap<(u8, u8), Vec<String>> = BTreeMap::new();
        for (p, salida) in pasos.iter().zip(salidas.iter().skip(1)) {
            let Paso::Pedir { unidad, incidente, .. } = p else { continue };
            for e in salida {
                if let Evento::Derivacion { a, .. } = e { destinos.entry((*unidad, *incidente)).or_default().push(a.0.clone()); }
            }
        }
        for (paciente, lista) in destinos {
            let distintos: BTreeSet<_> = lista.iter().collect();
            prop_assert_eq!(distintos.len(), lista.len(), "{:?} repitió: {:?}", paciente, lista);
            prop_assert!(lista.len() <= 1, "con 2 clínicas hay a lo más 1 derivación: {:?}", lista);
        }
    }

    /// Determinismo: la misma secuencia da exactamente los mismos eventos.
    #[test]
    fn misma_entrada_misma_salida(c3 in capacidad(), c5 in capacidad(), pasos in prop::collection::vec(paso(), 0..60)) {
        prop_assert_eq!(correr(c3, c5, &pasos, &mut |_| {}), correr(c3, c5, &pasos, &mut |_| {}));
    }
}
