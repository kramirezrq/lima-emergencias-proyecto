//! El mapa con pesos: un `StableGraph` cuyas aristas nunca se borran, así que sus índices no
//! cambian al cerrar, reabrir o recargar calles.
use crate::calle::{Calle, CausaDePeso, Cierre};
use crate::error::ErrorDeCalles;
use lima_contratos::{AristaId, MapaDeLima, NodoId};
use petgraph::stable_graph::{EdgeIndex, NodeIndex, StableUnGraph};
use std::collections::{BTreeMap, HashMap};

/// Qué pasó al aplicar una orden de cierre.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Novedad {
    /// La calle estaba abierta y quedó cerrada: hay que publicar `CalleCerrada`.
    Cerrada,
    /// Ya estaba cerrada: solo se conserva el vencimiento más restrictivo. No se publica nada.
    Prorrogada,
}

/// Foto de una calle, para comparar réplicas y para las pruebas.
#[derive(Debug, Clone, PartialEq)]
pub struct EstadoDeCalle {
    pub arista: AristaId,
    pub extremos: (NodoId, NodoId),
    pub cerrada: bool,
    pub peso_s: f64,
}

pub struct RedVial {
    pub(crate) grafo: StableUnGraph<NodoId, Calle>,
    pub(crate) nodos: HashMap<NodoId, NodeIndex>,
    aristas: BTreeMap<AristaId, EdgeIndex>,
}

/// De dos vencimientos gana el que mantiene la calle cerrada más tiempo; indefinido gana siempre.
fn mas_restrictivo(a: Option<f64>, b: Option<f64>) -> Option<f64> {
    Some(a?.max(b?))
}

impl RedVial {
    pub fn desde_mapa(mapa: &MapaDeLima) -> Self {
        let mut grafo = StableUnGraph::<NodoId, Calle>::default();
        let nodos: HashMap<NodoId, NodeIndex> = mapa.nodos.iter().map(|n| (n.id, grafo.add_node(n.id))).collect();
        let mut aristas = BTreeMap::new();
        for a in &mapa.aristas {
            let (Some(&u), Some(&v)) = (nodos.get(&a.u), nodos.get(&a.v)) else { continue };
            aristas.insert(a.id, grafo.add_edge(u, v, Calle::nueva(a)));
        }
        Self { grafo, nodos, aristas }
    }

    /// El grafo de calles, de solo lectura (por ejemplo, para el oráculo de las pruebas).
    pub fn grafo(&self) -> &StableUnGraph<NodoId, Calle> {
        &self.grafo
    }

    /// Índice interno de un nodo del mapa en el grafo.
    pub fn indice_de(&self, nodo: NodoId) -> Option<NodeIndex> {
        self.nodos.get(&nodo).copied()
    }

    pub fn calle(&self, arista: AristaId) -> Result<&Calle, ErrorDeCalles> {
        let inexistente = ErrorDeCalles::AristaInexistente(arista.0);
        self.aristas.get(&arista).and_then(|&i| self.grafo.edge_weight(i)).ok_or(inexistente)
    }

    fn calle_mut(&mut self, arista: AristaId) -> Result<&mut Calle, ErrorDeCalles> {
        let inexistente = ErrorDeCalles::AristaInexistente(arista.0);
        let indice = self.aristas.get(&arista).copied();
        indice.and_then(|i| self.grafo.edge_weight_mut(i)).ok_or(inexistente)
    }

    /// Cierra la calle. Si ya estaba cerrada, la orden nueva solo puede alargar el cierre.
    pub fn cerrar(&mut self, arista: AristaId, cierre: Cierre) -> Result<Novedad, ErrorDeCalles> {
        let vigente = self.calle_mut(arista)?.cierre_mut();
        let Some(previo) = vigente else {
            *vigente = Some(cierre);
            return Ok(Novedad::Cerrada);
        };
        previo.vence_s = mas_restrictivo(previo.vence_s, cierre.vence_s);
        Ok(Novedad::Prorrogada)
    }

    /// Reabre la calle. Sus recargos no se tocan: sin recargos vuelve a su peso original.
    pub fn reabrir(&mut self, arista: AristaId) -> Result<(), ErrorDeCalles> {
        let vigente = self.calle_mut(arista)?.cierre_mut();
        if vigente.take().is_none() {
            return Err(ErrorDeCalles::NoEstabaCerrada(arista.0));
        }
        Ok(())
    }

    /// Calles cuyo cierre con duración ya venció en `ahora_s`, en orden de identificador.
    pub fn vencidas(&self, ahora_s: f64) -> Vec<AristaId> {
        let vencio = |c: &Calle| c.cierre().and_then(|x| x.vence_s).is_some_and(|t| t <= ahora_s);
        self.calles().filter(|c| vencio(c)).map(Calle::id).collect()
    }

    /// Fija el recargo de una causa (1 = sin recargo). Devuelve el peso vigente en segundos.
    /// Solo se aceptan recargos: un factor menor que 1 haría la calle más rápida que su base.
    pub fn ajustar_peso(&mut self, arista: AristaId, causa: CausaDePeso, factor: f64) -> Result<f64, ErrorDeCalles> {
        if !factor.is_finite() || factor < 1.0 {
            return Err(ErrorDeCalles::FactorInvalido(factor));
        }
        let calle = self.calle_mut(arista)?;
        calle.fijar_factor(causa, factor);
        Ok(calle.peso_s())
    }

    pub fn esta_cerrada(&self, arista: AristaId) -> bool {
        self.calle(arista).is_ok_and(Calle::esta_cerrada)
    }

    pub fn cerradas(&self) -> Vec<AristaId> {
        self.calles().filter(|c| c.esta_cerrada()).map(Calle::id).collect()
    }

    fn calles(&self) -> impl Iterator<Item = &Calle> {
        self.aristas.values().filter_map(|&i| self.grafo.edge_weight(i))
    }

    /// Estado de todas las calles, en orden de identificador.
    pub fn instantanea(&self) -> Vec<EstadoDeCalle> {
        let foto = |(&arista, &i): (&AristaId, &EdgeIndex)| {
            let (u, v) = self.grafo.edge_endpoints(i)?;
            let calle = self.grafo.edge_weight(i)?;
            let extremos = (self.grafo[u], self.grafo[v]);
            Some(EstadoDeCalle { arista, extremos, cerrada: calle.esta_cerrada(), peso_s: calle.peso_s() })
        };
        self.aristas.iter().filter_map(foto).collect()
    }
}
