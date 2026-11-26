use lima_contratos::{
    doctrina::CruceSerenazgo, Doctrina, Incidente, TipoAmbulancia, TipoUnidad, Unidad,
};

pub(crate) fn compatible(u: &Unidad, i: &Incidente, d: &Doctrina) -> bool {
    if u.tipo == TipoUnidad::Ambulancia {
        if let Some(minimo) = d.ambulancia_para(i) {
            let Some(tipo) = u.tipo_ambulancia else {
                return false;
            };
            if rango(tipo) < rango(minimo) {
                return false;
            }
        }
    }
    if u.distrito == i.distrito {
        return true;
    }
    let cruce = &d.reglas.permitir_cruce_distrito;
    match u.tipo {
        TipoUnidad::Ambulancia => cruce.samu,
        TipoUnidad::Bomberos => cruce.bomberos,
        TipoUnidad::Policia => cruce.policia,
        TipoUnidad::Serenazgo => match cruce.serenazgo {
            CruceSerenazgo::Nunca => false,
            CruceSerenazgo::Siempre => true,
            // Precondición del escenario: unidades e incidentes de la provincia de Lima.
            // El contrato no transporta provincias: esto no valida geografía externa.
            CruceSerenazgo::SoloUrgenciaMismaProvincia => i.gravedad >= 4,
        },
    }
}

fn rango(tipo: TipoAmbulancia) -> u8 {
    match tipo {
        TipoAmbulancia::I => 1,
        TipoAmbulancia::II => 2,
        TipoAmbulancia::III => 3,
    }
}
