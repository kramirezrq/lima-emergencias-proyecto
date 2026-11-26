use lima_aguila_nucleo::{estados_de_planes, Comandante, Datos, ErrorDeComando, EstadoDePlan, PuertoComandante, Catalogo, Sesion};
use lima_contratos::doctrina::Reglas;
use lima_contratos::{Evento, Mensaje, Plan, PlanId};

fn reglas() -> Reglas { Datos::incluidos().unwrap().doctrina.reglas }

fn propuesto(id: u32) -> Mensaje {
    let plan = Plan { plan_id: PlanId(id), asignaciones: vec![], flujo: 0, demanda_total: 0, deficit: vec![] };
    Mensaje { t: 20.0, origen: "despachador".into(), evento: Evento::PlanPropuesto { plan } }
}

fn aprobado(id: u32) -> Mensaje {
    Mensaje { t: 30.0, origen: "comandante".into(), evento: Evento::PlanAprobado { plan_id: PlanId(id) } }
}

#[test]
fn aprobar_un_plan_propuesto_publica_plan_aprobado_del_comandante() {
    let (reglas, registro) = (reglas(), vec![propuesto(7)]);
    let mut c = Comandante { reglas: &reglas, registro: &registro, ahora_s: 25.0 };
    let m = c.aprobar(PlanId(7)).unwrap();
    assert_eq!((m.t, m.origen.as_str()), (25.0, "comandante"));
    assert_eq!(m.evento, Evento::PlanAprobado { plan_id: PlanId(7) });
}

#[test]
fn no_se_decide_sobre_un_plan_desconocido_o_ya_decidido() {
    let (reglas, registro) = (reglas(), vec![propuesto(7), aprobado(7)]);
    let mut c = Comandante { reglas: &reglas, registro: &registro, ahora_s: 40.0 };
    assert_eq!(c.aprobar(PlanId(9)), Err(ErrorDeComando::PlanDesconocido(9)));
    assert_eq!(c.aprobar(PlanId(7)), Err(ErrorDeComando::NoEstaPropuesto(7)));
    assert_eq!(c.rechazar(PlanId(7), "x"), Err(ErrorDeComando::NoEstaPropuesto(7)));
}

#[test]
fn rechazar_e_invalidar_exigen_motivo() {
    let reglas = reglas();
    let registro = vec![propuesto(1), propuesto(2), aprobado(2)];
    let mut c = Comandante { reglas: &reglas, registro: &registro, ahora_s: 40.0 };
    assert_eq!(c.rechazar(PlanId(1), "  "), Err(ErrorDeComando::MotivoVacio));
    assert_eq!(c.invalidar(PlanId(2), ""), Err(ErrorDeComando::MotivoVacio));
    let m = c.invalidar(PlanId(2), " vía cortada ").unwrap();
    assert_eq!(m.evento, Evento::PlanInvalidado { plan_id: PlanId(2), motivo: "vía cortada".into() });
    assert_eq!(c.invalidar(PlanId(1), "x"), Err(ErrorDeComando::NoEstaAprobado(1)));
}

#[test]
fn la_doctrina_manda_sobre_aprobar_e_invalidar() {
    let mut reglas = reglas();
    reglas.requiere_aprobacion = false;
    reglas.permitir_invalidar_plan_aprobado = false;
    let registro = vec![propuesto(1), propuesto(2), aprobado(2)];
    let mut c = Comandante { reglas: &reglas, registro: &registro, ahora_s: 40.0 };
    assert_eq!(c.aprobar(PlanId(1)), Err(ErrorDeComando::SinAprobacion));
    assert_eq!(c.invalidar(PlanId(2), "x"), Err(ErrorDeComando::InvalidarProhibido));
}

#[test]
fn el_estado_de_los_planes_sale_del_registro() {
    let mut registro = vec![propuesto(1), propuesto(2), aprobado(2)];
    registro.push(Mensaje { t: 50.0, origen: "comandante".into(), evento: Evento::PlanRechazado { plan_id: PlanId(1), motivo: "x".into() } });
    let estados = estados_de_planes(&registro);
    assert_eq!(estados[&PlanId(1)], EstadoDePlan::Rechazado);
    assert_eq!(estados[&PlanId(2)], EstadoDePlan::Aprobado);
}

#[test]
fn en_el_hito_0_la_sesion_avisa_que_el_plan_en_vivo_llega_en_h1() {
    let (catalogo, datos) = (Catalogo::incluido().unwrap(), Datos::incluidos().unwrap());
    let mut sesion = Sesion::cargar(&catalogo, &datos, "incendio_con_heridos").unwrap();
    assert_eq!(sesion.aprobar(PlanId(1)), Err(ErrorDeComando::PlanDesconocido(1)));
}
