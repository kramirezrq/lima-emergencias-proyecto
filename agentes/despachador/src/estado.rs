use crate::{
    red::{repartir, Solicitud},
    Despachador,
};
use lima_contratos::*;
use std::collections::{BTreeMap, BTreeSet};

impl Despachador {
    pub(crate) fn registrar_incidente(&mut self, i: &Incidente, salida: &mut Vec<Evento>) {
        if self
            .incidentes
            .get(&i.id)
            .is_some_and(|anterior| anterior != i)
        {
            let afectados = self
                .aprobados
                .values()
                .chain(self.candidato.iter())
                .filter(|p| p.asignaciones.iter().any(|a| a.incidente == i.id))
                .map(|p| p.plan_id)
                .collect::<Vec<_>>();
            for id in afectados {
                self.invalidar(id, salida, true);
            }
        }
        self.incidentes.insert(i.id.clone(), i.clone());
    }

    pub(crate) fn disponible(&self, id: &UnidadId) -> bool {
        !self.averiadas.contains(id)
            && !self.sin_senal.contains(id)
            && !self.sin_acuse.contains_key(id)
            && !self
                .aprobados
                .values()
                .flat_map(|p| &p.asignaciones)
                .any(|a| &a.unidad == id)
    }

    pub(crate) fn calcular(&self, d: &Doctrina) -> Plan {
        let mut orden: Vec<_> = self.incidentes.values().cloned().collect();
        orden.sort_by(|a, b| {
            let pa = self
                .prioridades
                .get(&a.id)
                .copied()
                .unwrap_or((f32::from(d.prioridad_base(a)) / 5.0, u32::MAX));
            let pb = self
                .prioridades
                .get(&b.id)
                .copied()
                .unwrap_or((f32::from(d.prioridad_base(b)) / 5.0, u32::MAX));
            pb.0.total_cmp(&pa.0)
                .then_with(|| pa.1.cmp(&pb.1))
                .then_with(|| a.id.cmp(&b.id))
        });
        let solicitudes = orden
            .into_iter()
            .map(|i| self.restante(i, d))
            .collect::<Vec<_>>();
        let us: Vec<_> = self
            .flota
            .values()
            .filter(|u| self.disponible(&u.id))
            .cloned()
            .collect();
        repartir(&solicitudes, &us, d)
    }

    fn restante(&self, incidente: Incidente, d: &Doctrina) -> Solicitud {
        let asignadas: Vec<_> = self
            .aprobados
            .values()
            .flat_map(|p| &p.asignaciones)
            .filter(|a| a.incidente == incidente.id)
            .collect();
        let mut cubierto = BTreeMap::<TipoUnidad, u8>::new();
        for a in &asignadas {
            if let Some(u) = self.flota.get(&a.unidad) {
                *cubierto.entry(u.tipo).or_default() += 1;
            }
        }
        let demanda = d
            .demanda_para(&incidente)
            .into_iter()
            .map(|(t, n)| (t, n.saturating_sub(cubierto.get(&t).copied().unwrap_or(0))))
            .collect();
        Solicitud {
            incidente,
            demanda,
            cupo: u32::from(d.reglas.max_unidades_por_incidente.min(12))
                .saturating_sub(asignadas.len() as u32),
        }
    }

    pub(crate) fn planes_de(&self, unidad: &UnidadId) -> BTreeSet<PlanId> {
        self.aprobados
            .values()
            .chain(self.candidato.iter())
            .filter(|p| p.asignaciones.iter().any(|a| &a.unidad == unidad))
            .map(|p| p.plan_id)
            .collect()
    }
}
