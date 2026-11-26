use crate::{
    error::ErrorDespacho,
    red::{repartir, Solicitud},
};
use lima_contratos::{puertos::Asignador, *};
use std::{cell::Cell, collections::BTreeMap};

/// Puerto independiente del bus; valida la doctrina y mantiene su propia secuencia de planes.
pub struct PlanificadorDespacho<'a> {
    doctrina: &'a Doctrina,
    secuencia: Cell<u32>,
}

impl<'a> PlanificadorDespacho<'a> {
    pub fn nuevo(doctrina: &'a Doctrina) -> Result<Self, ErrorDespacho> {
        doctrina.validar()?;
        Ok(Self {
            doctrina,
            secuencia: Cell::new(0),
        })
    }

    pub fn intentar_asignar(
        &self,
        incidentes: &[Incidente],
        libres: &[Unidad],
    ) -> Result<Plan, ErrorDespacho> {
        let numero = self
            .secuencia
            .get()
            .checked_add(1)
            .ok_or(ErrorDespacho::PlanesAgotados)?;
        let mut unicos = BTreeMap::new();
        for i in incidentes {
            unicos.entry(i.id.clone()).or_insert_with(|| i.clone());
        }
        let mut orden: Vec<_> = unicos.into_values().collect();
        orden.sort_by_key(|i| {
            (
                std::cmp::Reverse(self.doctrina.prioridad_base(i)),
                i.id.clone(),
            )
        });
        let solicitudes: Vec<_> = orden
            .into_iter()
            .map(|i| Solicitud {
                demanda: self.doctrina.demanda_para(&i),
                incidente: i,
                cupo: u32::from(self.doctrina.reglas.max_unidades_por_incidente.min(12)),
            })
            .collect();
        let unidades: BTreeMap<_, _> = libres.iter().map(|u| (u.id.clone(), u.clone())).collect();
        let mut plan = repartir(
            &solicitudes,
            &unidades.into_values().collect::<Vec<_>>(),
            self.doctrina,
        );
        plan.plan_id = PlanId(numero);
        self.secuencia.set(numero);
        Ok(plan)
    }
}

impl Asignador for PlanificadorDespacho<'_> {
    fn asignar(&self, incidentes: &[Incidente], libres: &[Unidad]) -> Plan {
        // El contrato infalible no expresa agotamiento; 0 es un centinela no publicable.
        // Quien necesite el diagnóstico usa intentar_asignar, que no reutiliza un id válido.
        self.intentar_asignar(incidentes, libres)
            .unwrap_or_else(|_| Plan {
                plan_id: PlanId(0),
                asignaciones: vec![],
                flujo: 0,
                demanda_total: 0,
                deficit: vec![],
            })
    }
}
