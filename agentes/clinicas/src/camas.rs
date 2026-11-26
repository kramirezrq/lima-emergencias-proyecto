//! Camas de una clínica (tres pabellones) y la manija compartida que implementa el puerto
//! `AlmacenDeCamas`. La reserva atómica vive en `pabellon.rs`.
use crate::error::ErrorDeClinicas;
use crate::pabellon::Pabellon;
use crate::politica::{sigla, ESPECIALIDADES};
use lima_contratos::puertos::AlmacenDeCamas;
use lima_contratos::{CamaId, Especialidad, Libres};
use std::sync::Arc;

/// Las tres especialidades de una clínica.
#[derive(Debug)]
pub struct CamasDeClinica {
    uci: Pabellon,
    emerg: Pabellon,
    gen: Pabellon,
}

impl CamasDeClinica {
    pub fn nuevas(capacidad: Libres) -> Self {
        Self {
            uci: Pabellon::nuevo(capacidad.uci),
            emerg: Pabellon::nuevo(capacidad.emerg),
            gen: Pabellon::nuevo(capacidad.gen),
        }
    }

    pub fn pabellon(&self, e: Especialidad) -> &Pabellon {
        match e {
            Especialidad::Uci => &self.uci,
            Especialidad::Emerg => &self.emerg,
            Especialidad::Gen => &self.gen,
        }
    }

    pub fn libres(&self) -> Libres {
        Libres { uci: self.uci.libres(), emerg: self.emerg.libres(), gen: self.gen.libres() }
    }

    pub fn capacidad(&self) -> Libres {
        Libres { uci: self.uci.capacidad(), emerg: self.emerg.capacidad(), gen: self.gen.capacidad() }
    }
}

/// Manija compartida: se clona (una por hilo) y todas apuntan a las mismas camas.
#[derive(Debug, Clone)]
pub struct ManijaDeCamas(Arc<CamasDeClinica>);

impl ManijaDeCamas {
    pub fn nueva(capacidad: Libres) -> Self {
        Self(Arc::new(CamasDeClinica::nuevas(capacidad)))
    }

    pub fn tomar(&self, e: Especialidad) -> Option<CamaId> {
        self.0.pabellon(e).tomar().map(|n| nombre_de_cama(e, n))
    }

    pub fn tomar_cama(&self, cama: &CamaId) -> bool {
        leer_cama(cama).is_some_and(|(e, n)| self.0.pabellon(e).tomar_numero(n))
    }

    pub fn soltar(&self, cama: &CamaId) -> Result<(), ErrorDeClinicas> {
        let (e, n) = leer_cama(cama).ok_or_else(|| ErrorDeClinicas::CamaInexistente(cama.clone()))?;
        match self.0.pabellon(e).soltar(n) {
            Some(true) => Ok(()),
            Some(false) => Err(ErrorDeClinicas::CamaYaLibre(cama.clone())),
            None => Err(ErrorDeClinicas::CamaInexistente(cama.clone())),
        }
    }

    pub fn libres(&self) -> Libres {
        self.0.libres()
    }

    pub fn capacidad(&self) -> Libres {
        self.0.capacidad()
    }

    pub fn camas(&self) -> &CamasDeClinica {
        &self.0
    }

    /// Todas las camas tomadas de la clínica, como `UCI-1`, `GEN-3`.
    pub fn tomadas(&self) -> Vec<CamaId> {
        ESPECIALIDADES
            .iter()
            .flat_map(|e| self.0.pabellon(*e).tomadas().into_iter().map(|n| nombre_de_cama(*e, n)))
            .collect()
    }
}

/// El puerto oficial de E9 (`contratos/src/puertos.rs`).
impl AlmacenDeCamas for ManijaDeCamas {
    fn reservar(&mut self, especialidad: Especialidad) -> bool {
        self.tomar(especialidad).is_some()
    }

    fn libres(&self) -> Libres {
        self.0.libres()
    }
}

/// `UCI-2`: la sigla de la especialidad y el número de cama.
pub fn nombre_de_cama(e: Especialidad, numero: u8) -> CamaId {
    CamaId(format!("{}-{numero}", sigla(e)))
}

/// Lo inverso de `nombre_de_cama`.
pub fn leer_cama(cama: &CamaId) -> Option<(Especialidad, u8)> {
    let (prefijo, numero) = cama.0.split_once('-')?;
    let e = ESPECIALIDADES.into_iter().find(|e| sigla(*e) == prefijo)?;
    Some((e, numero.parse().ok().filter(|n| *n > 0)?))
}

#[cfg(test)]
mod pruebas {
    use super::*;

    #[test]
    fn soltar_devuelve_la_cama_y_se_reusa() {
        let m = ManijaDeCamas::nueva(Libres { uci: 2, emerg: 0, gen: 0 });
        let a = m.tomar(Especialidad::Uci).unwrap();
        assert_eq!(a.0, "UCI-1");
        m.soltar(&a).unwrap();
        assert_eq!(m.soltar(&a), Err(ErrorDeClinicas::CamaYaLibre(a.clone())));
        assert_eq!(m.tomar(Especialidad::Uci), Some(a));
    }

    #[test]
    fn soltar_una_cama_inexistente_es_error() {
        let m = ManijaDeCamas::nueva(Libres { uci: 1, emerg: 0, gen: 0 });
        for nombre in ["UCI-9", "UCI-0", "XYZ-1", "UCI"] {
            assert_eq!(m.soltar(&CamaId::nuevo(nombre)), Err(ErrorDeClinicas::CamaInexistente(CamaId::nuevo(nombre))));
        }
    }

    #[test]
    fn el_puerto_cuenta_igual_que_libres() {
        let mut m = ManijaDeCamas::nueva(Libres { uci: 1, emerg: 2, gen: 0 });
        assert!(m.reservar(Especialidad::Emerg));
        assert!(!m.reservar(Especialidad::Gen));
        assert_eq!(AlmacenDeCamas::libres(&m), Libres { uci: 1, emerg: 1, gen: 0 });
        assert_eq!(m.tomadas(), vec![CamaId::nuevo("EMERG-1")]);
    }
}
