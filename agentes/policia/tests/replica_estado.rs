mod comun;
use agente_policia::{ErrorReplicaPolicial, ReplicaPolicial};
use lima_contratos::*;
fn gps(t: f64, nodo: u32, restante: f64) -> Mensaje {
    Mensaje {
        t,
        origen: "policia".into(),
        evento: Evento::UnidadEn {
            unidad: UnidadId::nuevo("PAT-01"),
            nodo: NodoId(nodo),
            restante_m: restante,
        },
    }
}
#[test]
fn valida_identidad_origen_y_datos_antes_de_crear_estado() {
    for nombre in ["", "policia", "con espacio"] {
        assert!(ReplicaPolicial::nueva(nombre).is_err());
    }
    let mut r = ReplicaPolicial::nueva("replica-1").unwrap();
    let m = comun::mapa();
    let mut ajeno = gps(1.0, 0, 20.0);
    ajeno.origen = "infraestructura".into();
    assert_eq!(r.aplicar(&ajeno, &m), Err(ErrorReplicaPolicial::Origen));
    for e in [
        gps(f64::NAN, 0, 1.0),
        gps(-1.0, 0, 1.0),
        gps(1.0, 9999, 1.0),
        gps(1.0, 0, -1.0),
        gps(1.0, 0, f64::INFINITY),
    ] {
        assert_eq!(r.aplicar(&e, &m), Err(ErrorReplicaPolicial::Datos));
    }
    assert!(r.estado().is_empty());
    assert_eq!(r.aplicadas(), 0);
}
#[test]
fn duplicado_y_atrasado_no_revierten_ni_el_conflicto_muta() {
    let m = comun::mapa();
    let mut r = ReplicaPolicial::nueva("replica-1").unwrap();
    assert!(r.aplicar(&gps(2.0, 1, 10.0), &m).unwrap());
    let antes = r.estado().clone();
    assert!(!r.aplicar(&gps(2.0, 1, 10.0), &m).unwrap());
    assert!(!r.aplicar(&gps(1.0, 0, 20.0), &m).unwrap());
    assert_eq!(r.aplicar(&gps(2.0, 0, 20.0), &m), Err(ErrorReplicaPolicial::Conflicto));
    assert_eq!(r.estado(), &antes);
    assert_eq!(r.aplicadas(), 1);
}
#[test]
fn replica_averia_sin_borrar_posicion_y_rechaza_causa_vacia() {
    let m = comun::mapa();
    let mut r = ReplicaPolicial::nueva("replica-1").unwrap();
    r.aplicar(&gps(2.0, 1, 10.0), &m).unwrap();
    let averia = |t, causa: &str| Mensaje {
        t,
        origen: "policia".into(),
        evento: Evento::UnidadAveriada { unidad: UnidadId::nuevo("PAT-01"), causa: causa.into() },
    };
    assert_eq!(r.aplicar(&averia(3.0, " "), &m), Err(ErrorReplicaPolicial::Datos));
    assert!(r.aplicar(&averia(3.0, "falla real simulada"), &m).unwrap());
    assert!(!r.aplicar(&averia(2.5, "vieja"), &m).unwrap());
    assert!(!r.aplicar(&averia(3.0, "falla real simulada"), &m).unwrap());
    assert_eq!(r.aplicar(&averia(3.0, "contradictoria"), &m), Err(ErrorReplicaPolicial::Conflicto));
    let estado = &r.estado()[&UnidadId::nuevo("PAT-01")];
    assert_eq!(estado.posicion.as_ref().unwrap().nodo, NodoId(1));
    assert_eq!(estado.averia.as_ref().unwrap().t, 3.0);
    assert_eq!(r.aplicadas(), 2);
}
#[test]
fn replay_atrasado_converge_y_una_replica_no_modifica_la_otra() {
    let m = comun::mapa();
    let mensajes = [gps(1.0, 0, 30.0), gps(2.0, 1, 20.0), gps(3.0, 2, 10.0)];
    let mut a = ReplicaPolicial::nueva("replica-a").unwrap();
    let mut b = ReplicaPolicial::nueva("replica-b").unwrap();
    for x in &mensajes {
        a.aplicar(x, &m).unwrap();
    }
    for x in mensajes.iter().rev() {
        b.aplicar(x, &m).unwrap();
    }
    assert_eq!(a.estado(), b.estado());
    let antes = b.estado().clone();
    a.aplicar(&gps(4.0, 3, 0.0), &m).unwrap();
    assert_eq!(b.estado(), &antes);
}
