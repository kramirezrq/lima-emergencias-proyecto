//! Derivación: la clínica con cupo más cercana (en tiempo de viaje) que el paciente no visitó.
//! Termina siempre: las visitadas crecen en cada paso y no pueden pasar del total de clínicas.
use crate::politica::sigla;
use crate::red::RedDeClinicas;
use lima_contratos::{ClinicaId, Especialidad};
use std::collections::BTreeSet;

/// Siguiente clínica para el paciente, o `None` si en toda la red no queda cupo sin visitar.
pub fn elegir_destino(
    red: &RedDeClinicas,
    origen: &ClinicaId,
    e: Especialidad,
    visitadas: &BTreeSet<ClinicaId>,
) -> Option<ClinicaId> {
    red.por_cercania(origen)
        .into_iter()
        .filter(|c| !visitadas.contains(&c.id))
        .find(|c| c.camas.libres().de(e) > 0)
        .map(|c| c.id.clone())
}

/// Motivo que se lee solo: `sin cupo UCI; visitadas CLI-03, CLI-04`.
pub fn motivo(e: Especialidad, visitadas: &BTreeSet<ClinicaId>) -> String {
    let lista: Vec<&str> = visitadas.iter().map(|c| c.0.as_str()).collect();
    format!("sin cupo {}; visitadas {}", sigla(e), lista.join(", "))
}

#[cfg(test)]
mod pruebas {
    use super::*;
    use lima_contratos::{Libres, MapaDeLima};

    fn red(cli03: Libres, cli05: Libres) -> RedDeClinicas {
        let mapa = MapaDeLima::desde_json(include_str!("../../../datos/mapa_ejemplo.json")).unwrap();
        RedDeClinicas::con_camas(&mapa, &[(ClinicaId::nuevo("CLI-03"), cli03), (ClinicaId::nuevo("CLI-05"), cli05)])
            .unwrap()
    }

    const LLENA: Libres = Libres { uci: 0, emerg: 0, gen: 0 };
    const UNA_UCI: Libres = Libres { uci: 1, emerg: 0, gen: 0 };

    #[test]
    fn elige_la_otra_si_tiene_cupo() {
        let r = red(LLENA, UNA_UCI);
        let visitadas = BTreeSet::from([ClinicaId::nuevo("CLI-03")]);
        assert_eq!(elegir_destino(&r, &ClinicaId::nuevo("CLI-03"), Especialidad::Uci, &visitadas).unwrap().0, "CLI-05");
    }

    #[test]
    fn salta_las_visitadas_y_las_llenas() {
        let r = red(LLENA, UNA_UCI);
        let todas = BTreeSet::from([ClinicaId::nuevo("CLI-03"), ClinicaId::nuevo("CLI-05")]);
        assert_eq!(elegir_destino(&r, &ClinicaId::nuevo("CLI-03"), Especialidad::Uci, &todas), None);
        assert_eq!(elegir_destino(&r, &ClinicaId::nuevo("CLI-03"), Especialidad::Gen, &BTreeSet::new()), None);
    }

    #[test]
    fn el_motivo_dice_que_falto_y_por_donde_paso() {
        let v = BTreeSet::from([ClinicaId::nuevo("CLI-03")]);
        assert_eq!(motivo(Especialidad::Uci, &v), "sin cupo UCI; visitadas CLI-03");
    }
}
