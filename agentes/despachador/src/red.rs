//! Red: fuente -> cupo por tipo -> unidad -> demanda tipo/incidente -> incidente -> sumidero.
use crate::{flujo::maximo, politica::compatible};
use lima_contratos::*;

const TIPOS: [TipoUnidad; 4] = [
    TipoUnidad::Ambulancia,
    TipoUnidad::Bomberos,
    TipoUnidad::Policia,
    TipoUnidad::Serenazgo,
];

pub(crate) struct Solicitud {
    pub incidente: Incidente,
    pub demanda: Demanda,
    pub cupo: u32,
}

pub(crate) fn repartir(solicitudes: &[Solicitud], unidades: &[Unidad], d: &Doctrina) -> Plan {
    let base_u = 5;
    let base_demanda = base_u + unidades.len();
    let base_i = base_demanda + solicitudes.len() * 4;
    let fin = base_i + solicitudes.len();
    let mut red = vec![vec![0; fin + 1]; fin + 1];
    conectar_tipos(&mut red, unidades, d);
    for (indice, u) in unidades.iter().enumerate() {
        let tipo = TIPOS.iter().position(|t| *t == u.tipo).unwrap_or(0);
        red[1 + tipo][base_u + indice] = 1;
        for (n, s) in solicitudes.iter().enumerate() {
            if s.demanda.get(&u.tipo).copied().unwrap_or(0) > 0 && compatible(u, &s.incidente, d) {
                red[base_u + indice][base_demanda + n * 4 + tipo] = 1;
            }
        }
    }
    for (n, s) in solicitudes.iter().enumerate() {
        for (tipo, t) in TIPOS.iter().enumerate() {
            red[base_demanda + n * 4 + tipo][base_i + n] =
                u32::from(s.demanda.get(t).copied().unwrap_or(0));
        }
        red[base_i + n][fin] = s.cupo;
    }
    let (flujo, residual) = maximo(&red, 0, fin);
    resultado(
        solicitudes,
        unidades,
        &residual,
        base_u,
        base_demanda,
        flujo,
    )
}

fn conectar_tipos(red: &mut [Vec<u32>], unidades: &[Unidad], d: &Doctrina) {
    for (indice, tipo) in TIPOS.iter().enumerate() {
        let total = unidades.iter().filter(|u| u.tipo == *tipo).count() as u32;
        let reserva = u32::from(d.reglas.reserva_minima.get(tipo).copied().unwrap_or(0));
        let reserva = if *tipo == TipoUnidad::Ambulancia {
            reserva.max(1)
        } else {
            reserva
        };
        red[0][indice + 1] = total.saturating_sub(reserva);
    }
}

fn resultado(
    ss: &[Solicitud],
    us: &[Unidad],
    r: &[Vec<u32>],
    bu: usize,
    bd: usize,
    flujo: u32,
) -> Plan {
    let mut plan = Plan {
        plan_id: PlanId(0),
        asignaciones: vec![],
        flujo,
        demanda_total: 0,
        deficit: vec![],
    };
    for (n, s) in ss.iter().enumerate() {
        for (tipo, t) in TIPOS.iter().enumerate() {
            let mut asignadas = 0;
            for (indice, u) in us.iter().enumerate() {
                if u.tipo != *t || r[bd + n * 4 + tipo][bu + indice] == 0 {
                    continue;
                }
                plan.asignaciones.push(Asignacion {
                    unidad: u.id.clone(),
                    incidente: s.incidente.id.clone(),
                    tipo_ambulancia: u.tipo_ambulancia,
                });
                asignadas += 1;
            }
            let pedidas = s.demanda.get(t).copied().unwrap_or(0);
            plan.demanda_total += u32::from(pedidas);
            if pedidas > asignadas {
                plan.deficit.push(Faltante {
                    incidente: s.incidente.id.clone(),
                    tipo: *t,
                    faltan: pedidas - asignadas,
                });
            }
        }
    }
    plan
}
