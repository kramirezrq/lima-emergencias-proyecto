//! Lo que Policía sabe del estado de las calles. Lo arma solo con eventos: `CalleCerrada` y
//! `CalleReabierta` de Infraestructura. Los recargos de peso quedan listos para cuando exista
//! un evento que los publique (hoy no está en los contratos).
use crate::astar::ruta_minima;
use crate::calles::{GrafoDeCalles, Tramo};
use crate::error::ErrorDeTransito;
use lima_contratos::puertos::PlanificadorDeRuta;
use lima_contratos::{AristaId, MapaDeLima, NodoId, Ruta};
use std::collections::{HashMap, HashSet};

#[derive(Debug, Clone, Default)]
pub struct Transito {
    cerradas: HashSet<AristaId>,
    /// Calles con un `CalleReabierta` posterior a su último cierre. Solo importa para las que el
    /// mapa ya traía cerradas: es lo que las habilita.
    reabiertas: HashSet<AristaId>,
    /// Recargo vigente de cada calle (tráfico e inundación ya combinados); sin entrada vale 1.
    factores: HashMap<AristaId, f64>,
}

impl Transito {
    /// `true` si la calle no estaba ya cerrada (un evento repetido devuelve `false`).
    pub fn cerrar(&mut self, arista: AristaId) -> bool {
        self.reabiertas.remove(&arista);
        self.cerradas.insert(arista)
    }

    /// `true` si cambió algo (un evento repetido devuelve `false`).
    pub fn reabrir(&mut self, arista: AristaId) -> bool {
        let estaba_cerrada = self.cerradas.remove(&arista);
        self.reabiertas.insert(arista) || estaba_cerrada
    }

    /// Cerrada por un evento `CalleCerrada` aún vigente.
    pub fn esta_cerrada(&self, arista: AristaId) -> bool {
        self.cerradas.contains(&arista)
    }

    /// Fija el recargo de una calle (1 lo quita). Solo recargos: con factores menores que 1 la
    /// heurística de A*, calculada con los costos base, dejaría de ser admisible.
    pub fn ajustar(&mut self, arista: AristaId, factor: f64) -> Result<(), ErrorDeTransito> {
        if !factor.is_finite() || factor < 1.0 {
            return Err(ErrorDeTransito::FactorInvalido(factor));
        }
        if factor == 1.0 {
            self.factores.remove(&arista);
        } else {
            self.factores.insert(arista, factor);
        }
        Ok(())
    }

    pub fn factor(&self, arista: AristaId) -> f64 {
        self.factores.get(&arista).copied().unwrap_or(1.0)
    }

    fn bloqueada(&self, tramo: &Tramo) -> bool {
        self.cerradas.contains(&tramo.arista) || (tramo.cerrada_en_mapa && !self.reabiertas.contains(&tramo.arista))
    }

    /// Costo para una patrulla: `None` si la calle está cerrada. Policía no tiene excepción.
    pub fn costo_policial(&self, tramo: &Tramo) -> Option<f64> {
        (!self.bloqueada(tramo)).then(|| tramo.costo_s * self.factor(tramo.arista))
    }

    /// Costo si no hubiera cierres. Solo sirve para estimar cuánto falta a un destino sin acceso;
    /// ninguna patrulla viaja con este costo.
    pub fn costo_sin_cierres(&self, tramo: &Tramo) -> Option<f64> {
        Some(tramo.costo_s * self.factor(tramo.arista))
    }
}

/// Puerto del núcleo: A* de Policía sobre el mapa dado, sin calles cerradas.
impl PlanificadorDeRuta for Transito {
    fn ruta(&self, mapa: &MapaDeLima, de: NodoId, a: NodoId) -> Option<Ruta> {
        let grafo = GrafoDeCalles::desde_mapa(mapa);
        ruta_minima(&grafo, |t| self.costo_policial(t), de, a).ok().map(|r| r.ruta)
    }
}
