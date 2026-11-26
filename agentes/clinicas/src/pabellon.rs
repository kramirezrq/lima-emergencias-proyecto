//! Un pabellón: las camas de una especialidad en una clínica. Cada cama es un `AtomicBool`
//! (true = tomada) y tomarla es un solo `compare_exchange`: si dos hilos llegan a la misma cama,
//! solo uno gana.
use std::sync::atomic::{AtomicBool, Ordering};

/// Las camas de una especialidad en una clínica.
#[derive(Debug)]
pub struct Pabellon {
    camas: Vec<AtomicBool>,
}

impl Pabellon {
    pub fn nuevo(capacidad: u8) -> Self {
        Self { camas: (0..capacidad).map(|_| AtomicBool::new(false)).collect() }
    }

    pub fn capacidad(&self) -> u8 {
        self.camas.len() as u8
    }

    /// Toma la primera cama libre y devuelve su número (desde 1), o `None` si no queda ninguna.
    pub fn tomar(&self) -> Option<u8> {
        self.camas.iter().enumerate().find_map(|(i, cama)| {
            // «si está libre (false), márcala tomada (true)» en un solo paso indivisible
            let gane = cama.compare_exchange(false, true, Ordering::AcqRel, Ordering::Acquire).is_ok();
            gane.then_some(i as u8 + 1)
        })
    }

    /// Versión ROTA a propósito (lee y después escribe): solo para la demo «romper».
    #[cfg(feature = "ingenuo")]
    pub fn tomar_ingenuo(&self) -> Option<u8> {
        for (i, cama) in self.camas.iter().enumerate() {
            if !cama.load(Ordering::Acquire) {
                std::thread::yield_now(); // ensancha la ventana de la carrera
                cama.store(true, Ordering::Release);
                return Some(i as u8 + 1);
            }
        }
        None
    }

    /// Toma una cama concreta (para restaurar una instantánea). `false` si ya estaba tomada.
    pub fn tomar_numero(&self, numero: u8) -> bool {
        let Some(cama) = self.camas.get(usize::from(numero).wrapping_sub(1)) else { return false };
        cama.compare_exchange(false, true, Ordering::AcqRel, Ordering::Acquire).is_ok()
    }

    /// Suelta la cama: `Some(true)` si estaba tomada, `Some(false)` si ya estaba libre, `None` si no existe.
    pub fn soltar(&self, numero: u8) -> Option<bool> {
        let cama = self.camas.get(usize::from(numero).wrapping_sub(1))?;
        Some(cama.swap(false, Ordering::AcqRel))
    }

    pub fn libres(&self) -> u8 {
        self.camas.iter().filter(|c| !c.load(Ordering::Acquire)).count() as u8
    }

    /// Números de las camas tomadas, en orden.
    pub fn tomadas(&self) -> Vec<u8> {
        (1..=self.capacidad()).filter(|n| self.camas[usize::from(*n) - 1].load(Ordering::Acquire)).collect()
    }
}

#[cfg(test)]
mod pruebas {
    use super::*;

    #[test]
    fn tomar_hasta_agotar() {
        let p = Pabellon::nuevo(3);
        assert_eq!([p.tomar(), p.tomar(), p.tomar(), p.tomar()], [Some(1), Some(2), Some(3), None]);
        assert_eq!(p.libres(), 0);
        assert_eq!(p.tomadas(), vec![1, 2, 3]);
    }

    #[test]
    fn soltar_y_tomar_un_numero() {
        let p = Pabellon::nuevo(2);
        assert!(p.tomar_numero(2));
        assert!(!p.tomar_numero(2), "ya estaba tomada");
        assert!(!p.tomar_numero(0) && !p.tomar_numero(3), "no existen");
        assert_eq!(p.soltar(2), Some(true));
        assert_eq!(p.soltar(2), Some(false), "ya estaba libre");
        assert_eq!(p.soltar(9), None);
    }
}
