//! Los 4 criterios de aceptación de docs/agentes/E9-clinicas.md, uno por prueba y con su nombre.
mod comun;
use agente_clinicas::{Clinicas, ManijaDeCamas, Politica};
use comun::{libres, mapa_surco, nombres, Banco};
use lima_contratos::{ClinicaId, Especialidad, Evento, IncidenteId, Libres, UnidadId};
use std::collections::{BTreeSet, HashSet};
use std::sync::Barrier;
use std::thread;

/// Criterio 1: 0 camas reservadas dos veces en una prueba concurrente con 8 hilos.
#[test]
fn ninguna_cama_dos_veces_con_8_hilos() {
    for _ in 0..200 {
        let manija = ManijaDeCamas::nueva(libres(20, 20, 40));
        let barrera = Barrier::new(8);
        let tomadas: Vec<_> = thread::scope(|s| {
            let hilos: Vec<_> = (0..8)
                .map(|h| {
                    let (m, b) = (manija.clone(), &barrera);
                    s.spawn(move || {
                        b.wait(); // todos arrancan a la vez
                        let mut mias = Vec::new();
                        let mut e =
                            [Especialidad::Uci, Especialidad::Emerg, Especialidad::Gen].into_iter().cycle().skip(h);
                        let mut vacios = 0;
                        while vacios < 3 {
                            match m.tomar(e.next().unwrap()) {
                                Some(cama) => {
                                    mias.push(cama);
                                    vacios = 0
                                }
                                None => vacios += 1,
                            }
                        }
                        mias
                    })
                })
                .collect();
            hilos.into_iter().flat_map(|h| h.join().unwrap()).collect()
        });
        let distintas: HashSet<_> = tomadas.iter().collect();
        assert_eq!(distintas.len(), tomadas.len(), "cama repetida");
        assert_eq!(tomadas.len(), 80, "deben tomarse todas las camas, ni una más");
        assert_eq!(manija.libres(), Libres::default());
    }
}

/// Criterio 2: la derivación termina y visita cada clínica a lo más una vez.
/// Cada cama retenida vence y otro paciente la ocupa, así el paciente P tiene que seguir derivándose.
#[test]
fn la_derivacion_visita_cada_clinica_a_lo_mas_una_vez() {
    let config = vec![
        (ClinicaId::nuevo("CLI-01"), libres(0, 1, 1)),
        (ClinicaId::nuevo("CLI-02"), libres(1, 1, 1)),
        (ClinicaId::nuevo("CLI-03"), libres(1, 1, 1)),
        (ClinicaId::nuevo("CLI-04"), libres(1, 1, 1)),
    ];
    let politica = Politica { retencion_s: 5.0, ..Politica::default() };
    let mut banco = Banco::nuevo(Clinicas::con_camas(config).con_politica(politica));
    banco.mapa = mapa_surco();
    banco.tick(0.0);
    let mut destinos = Vec::new();
    for paso in 0..10 {
        let t = 100.0 * paso as f64;
        let salida = banco.pedir(t, "AMB-P", "INC-P", "UCI", true);
        let Some(Evento::Derivacion { a, .. }) =
            salida.iter().find(|e| matches!(e, Evento::Derivacion { .. })).cloned()
        else {
            assert!(!nombres(&salida).contains(&"CamaReservada".to_string()), "no debió quedar cama libre");
            break;
        };
        destinos.push(a.clone());
        banco.tick(t + 10.0); // vence la retención
                              // otro paciente, mandado a esa clínica, se queda con la cama
        let otra = format!("AMB-{paso}");
        banco.enviar(
            t + 11.0,
            Evento::UnidadAsignada {
                unidad: UnidadId::nuevo(&otra),
                incidente: IncidenteId::nuevo("INC-X"),
                plan_id: None,
                destino: Some(a),
                tipo_ambulancia: None,
            },
        );
        assert!(nombres(&banco.pedir(t + 12.0, &otra, "INC-X", "UCI", false)).contains(&"CamaReservada".to_string()));
    }
    let distintos: BTreeSet<_> = destinos.iter().collect();
    assert_eq!(distintos.len(), destinos.len(), "repitió clínica: {destinos:?}");
    assert_eq!(destinos.len(), 3, "con 4 clínicas son a lo más 3 derivaciones");
    let espera = &banco.agente.estado().unwrap().espera;
    assert_eq!(espera.len(), 1, "P queda en espera, no rechazado");
}

/// Criterio 3: con `riesgo_vital` nunca hay rechazo, solo derivación por falta de cupo.
#[test]
fn riesgo_vital_nunca_se_rechaza() {
    for (cli03, cli05, esperado) in [
        (libres(1, 0, 0), libres(0, 0, 0), "CamaReservada"),
        (libres(0, 0, 0), libres(1, 0, 0), "Derivacion"),
        (libres(0, 0, 0), libres(0, 0, 0), "nada: queda en espera"),
    ] {
        let config = vec![(ClinicaId::nuevo("CLI-03"), cli03), (ClinicaId::nuevo("CLI-05"), cli05)];
        let mut banco = Banco::nuevo(Clinicas::con_camas(config));
        banco.tick(0.0);
        let salida = banco.pedir(10.0, "AMB-01", "INC-1", "UCI", true);
        let principales: Vec<String> = nombres(&salida).into_iter().filter(|n| n != "CamasDisponibles").collect();
        match esperado {
            "CamaReservada" | "Derivacion" => assert_eq!(principales, vec![esperado.to_string()]),
            _ => {
                assert!(principales.is_empty(), "{principales:?}");
                assert_eq!(banco.agente.estado().unwrap().espera.len(), 1);
            }
        }
        // ningún evento de E9 es un rechazo: solo estos tres existen
        assert!(salida.iter().all(|e| matches!(
            e,
            Evento::CamaReservada { .. } | Evento::Derivacion { .. } | Evento::CamasDisponibles { .. }
        )));
    }
}

/// Criterio 4: `CamasDisponibles` se republica al liberar una cama (vencimiento y alta).
#[test]
fn liberar_republica_camas_disponibles() {
    let politica = Politica { llegada_s: 100.0, estancia_uci_s: 55.0, ..Politica::default() };
    let config = vec![(ClinicaId::nuevo("CLI-03"), libres(2, 0, 0))];
    let mut banco = Banco::nuevo(Clinicas::con_camas(config).con_politica(politica));
    banco.tick(0.0);
    banco.pedir(10.0, "AMB-01", "INC-1", "UCI", false); // no llegará: vence en 110
    banco.pedir(10.0, "AMB-02", "INC-2", "UCI", false); // llega y luego tiene alta
    let disponibles = |eventos: &[Evento]| -> Option<u8> {
        eventos.iter().find_map(|e| match e {
            Evento::CamasDisponibles { clinica, libres } if clinica.0 == "CLI-03" => Some(libres.uci),
            _ => None,
        })
    };
    assert_eq!(disponibles(&banco.tick(50.0)), None, "nada cambió todavía");
    let nodo = banco.mapa.clinicas.iter().find(|c| c.id.0 == "CLI-03").unwrap().nodo;
    banco.enviar(60.0, Evento::UnidadEn { unidad: UnidadId::nuevo("AMB-02"), nodo, restante_m: 0.0 });
    assert_eq!(disponibles(&banco.tick(110.0)), Some(1), "vence la reserva de AMB-01");
    assert_eq!(disponibles(&banco.tick(115.0)), Some(2), "alta de AMB-02 (60 + 55)");
}

#[test]
fn pedido_repetido_no_toma_otra_cama_y_subir_de_nivel_suelta_la_vieja() {
    let mut banco = Banco::nuevo(Clinicas::default());
    banco.tick(0.0);
    assert!(nombres(&banco.pedir(1.0, "AMB-01", "INC-1", "GEN", false)).contains(&"CamaReservada".to_string()));
    assert!(banco.pedir(2.0, "AMB-01", "INC-1", "GEN", false).is_empty(), "repetido: nada nuevo");
    let salida = banco.pedir(3.0, "AMB-01", "INC-1", "UCI", false);
    let cli03 = salida.iter().find_map(|e| match e {
        Evento::CamasDisponibles { clinica, libres } if clinica.0 == "CLI-03" => Some(*libres),
        _ => None,
    });
    assert_eq!(cli03, Some(libres(0, 4, 10)), "toma UCI y devuelve la GEN");
}
