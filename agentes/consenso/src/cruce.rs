//! Cruce de distrito según `reglas.permitir_cruce_distrito` de la doctrina.
//! Serenazgo: solo por urgencia y dentro de la misma provincia (Ley 31297, art. 14).
use lima_contratos::doctrina::{CruceDeDistrito, CruceSerenazgo};
use lima_contratos::TipoUnidad;

/// Distritos de la Provincia Constitucional del Callao; el resto del mapa es provincia de Lima.
const CALLAO: [&str; 7] = [
    "callao",
    "bellavista",
    "carmen de la legua",
    "la perla",
    "la punta",
    "ventanilla",
    "mi peru",
];

pub fn provincia(distrito: &str) -> &'static str {
    let d = distrito.trim().to_lowercase().replace('ú', "u");
    if CALLAO.contains(&d.as_str()) {
        "Callao"
    } else {
        "Lima"
    }
}

/// ¿La doctrina permite que esta unidad cruce de `de` a `a`?
pub fn cruce_permitido(
    reglas: &CruceDeDistrito,
    tipo: TipoUnidad,
    urgencia: bool,
    de: &str,
    a: &str,
) -> bool {
    match tipo {
        TipoUnidad::Serenazgo => match reglas.serenazgo {
            CruceSerenazgo::Nunca => false,
            CruceSerenazgo::Siempre => true,
            CruceSerenazgo::SoloUrgenciaMismaProvincia => urgencia && provincia(de) == provincia(a),
        },
        TipoUnidad::Policia => reglas.policia,
        TipoUnidad::Bomberos => reglas.bomberos,
        TipoUnidad::Ambulancia => reglas.samu,
    }
}

#[cfg(test)]
mod pruebas {
    use super::*;

    fn reglas() -> CruceDeDistrito {
        CruceDeDistrito {
            serenazgo: CruceSerenazgo::SoloUrgenciaMismaProvincia,
            policia: true,
            bomberos: true,
            samu: true,
        }
    }

    #[test]
    fn serenazgo_sin_urgencia_no_cruza() {
        assert!(!cruce_permitido(
            &reglas(),
            TipoUnidad::Serenazgo,
            false,
            "Surco",
            "San Borja"
        ));
        assert!(cruce_permitido(
            &reglas(),
            TipoUnidad::Serenazgo,
            true,
            "Surco",
            "San Borja"
        ));
    }

    #[test]
    fn serenazgo_no_cruza_de_provincia() {
        assert!(!cruce_permitido(
            &reglas(),
            TipoUnidad::Serenazgo,
            true,
            "San Miguel",
            "La Perla"
        ));
    }

    #[test]
    fn pnp_bomberos_y_samu_cruzan_sin_restriccion() {
        for tipo in [
            TipoUnidad::Policia,
            TipoUnidad::Bomberos,
            TipoUnidad::Ambulancia,
        ] {
            assert!(cruce_permitido(&reglas(), tipo, false, "Surco", "Callao"));
        }
    }
}
