//! Hito 5: E9 recupera sus reservas si cae la central.
//! La central guarda la `Instantanea` como JSON; al volver, un E9 nuevo la restaura y sigue
//! decidiendo exactamente igual que si nunca se hubiera caído.
mod comun;
use agente_clinicas::{Clinicas, Instantanea, Politica};
use comun::{libres, Banco};
use lima_contratos::{ClinicaId, Evento, UnidadId};

fn agente() -> Clinicas {
    let config = vec![(ClinicaId::nuevo("CLI-03"), libres(1, 1, 0)), (ClinicaId::nuevo("CLI-05"), libres(1, 0, 1))];
    Clinicas::con_camas(config).con_politica(Politica { llegada_s: 300.0, ..Politica::default() })
}

/// Sin los `CamasDisponibles`, que el agente restaurado republica al arrancar (a propósito).
fn decisiones(eventos: Vec<Evento>) -> Vec<Evento> {
    eventos.into_iter().filter(|e| !matches!(e, Evento::CamasDisponibles { .. })).collect()
}

#[test]
fn vuelve_con_las_mismas_reservas_y_decide_igual() {
    let mut original = Banco::nuevo(agente());
    original.tick(0.0);
    original.pedir(10.0, "AMB-01", "INC-1", "UCI", true); // CLI-03 UCI-1
    original.pedir(11.0, "AMB-02", "INC-2", "UCI", true); // derivado a CLI-05, retenida
    original.pedir(12.0, "AMB-03", "INC-3", "UCI", true); // toda la red llena: espera
    let nodo = original.mapa.clinicas[0].nodo;
    original.enviar(13.0, Evento::UnidadEn { unidad: UnidadId::nuevo("AMB-01"), nodo, restante_m: 0.0 });

    // cae la central: se guarda la instantánea como JSON y se crea un E9 nuevo
    let guardada = serde_json::to_string(&original.agente.instantanea().unwrap()).unwrap();
    let leida: Instantanea = serde_json::from_str(&guardada).unwrap();
    let mut restaurado = Banco::nuevo(Clinicas::restaurada(leida));
    let al_volver = restaurado.tick(14.0);
    assert_eq!(al_volver.len(), 2, "republica CamasDisponibles de las 2 clínicas");
    original.tick(14.0);
    assert_eq!(restaurado.agente.instantanea(), original.agente.instantanea(), "mismo estado");

    // de aquí en adelante, las dos centrales deben decidir lo mismo
    let pasos: [(f64, &str, &str, &str); 3] =
        [(20.0, "AMB-02", "INC-2", "UCI"), (21.0, "AMB-04", "INC-4", "EMERG"), (22.0, "AMB-05", "INC-5", "GEN")];
    for (t, u, i, e) in pasos {
        assert_eq!(decisiones(original.pedir(t, u, i, e, true)), decisiones(restaurado.pedir(t, u, i, e, true)));
    }
    for t in [200.0, 320.0, 7_300.0] {
        assert_eq!(decisiones(original.tick(t)), decisiones(restaurado.tick(t)), "t = {t}");
    }
    assert_eq!(restaurado.agente.instantanea(), original.agente.instantanea());
}

#[test]
fn una_instantanea_con_una_cama_inexistente_no_arranca() {
    let mut banco = Banco::nuevo(agente());
    banco.tick(0.0);
    let mut i = banco.agente.instantanea().unwrap();
    i.tomadas[0].1.push(lima_contratos::CamaId::nuevo("UCI-9"));
    let mut roto = Banco::nuevo(Clinicas::restaurada(i));
    assert!(roto.tick(1.0).is_empty(), "no inventa camas: registra el error y no publica");
}
