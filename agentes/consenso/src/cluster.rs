//! Las réplicas de la central corriendo juntas sobre la red simulada, paso a paso.
use crate::log::{Comando, Entrada};
use crate::nodo::{ConfigRaft, NodoRaft};
use crate::red::Red;
use crate::rpc::Azar;
use std::collections::{BTreeMap, BTreeSet};
use thiserror::Error;

/// Resolución del reloj interno de Raft.
pub const PASO_MS: u64 = 10;
/// Si en este plazo el comando no se confirma, se reintenta con el líder que haya.
const REINTENTO_MS: u64 = 500;

#[derive(Debug, Error, PartialEq, Eq)]
pub enum ErrorDeConsenso {
    #[error("ninguna mayoría confirmó el comando en {0} ms")]
    SinMayoria(u64),
}

/// Dónde quedó confirmado un comando.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Confirmacion {
    pub indice: usize,
    pub termino: u64,
}

#[derive(Debug, Clone)]
pub struct Cluster {
    pub nodos: Vec<NodoRaft>,
    pub red: Red,
    azar: Azar,
    pub reloj_ms: u64,
    lideres: BTreeMap<u64, BTreeSet<usize>>,
    aplicado: usize,
}

impl Cluster {
    pub fn nuevo(total: usize, semilla: u64, config: ConfigRaft) -> Self {
        let mut azar = Azar::con_semilla(semilla);
        let nodos = (0..total)
            .map(|id| NodoRaft::nuevo(id, total, config, &mut azar))
            .collect();
        Self {
            nodos,
            red: Red::nueva(total),
            azar,
            reloj_ms: 0,
            lideres: BTreeMap::new(),
            aplicado: 0,
        }
    }

    pub fn paso(&mut self) {
        self.reloj_ms += PASO_MS;
        let mut salen = Vec::new();
        for sobre in self.red.entregar() {
            let para = sobre.para;
            salen.extend(self.nodos[para].recibir(sobre, &mut self.azar));
        }
        for id in 0..self.nodos.len() {
            if !self.red.viva(id) {
                continue;
            }
            salen.extend(self.nodos[id].tick(PASO_MS, &mut self.azar));
        }
        self.red.enviar(salen);
        self.anotar_lideres();
    }

    pub fn avanzar_hasta(&mut self, ms: u64) {
        while self.reloj_ms + PASO_MS <= ms {
            self.paso();
        }
    }

    fn anotar_lideres(&mut self) {
        for nodo in self
            .nodos
            .iter()
            .filter(|n| n.es_lider() && self.red.viva(n.id))
        {
            let nuevo = self
                .lideres
                .entry(nodo.termino)
                .or_default()
                .insert(nodo.id);

            if nuevo {
                tracing::info!(
                    nodo = nodo.id,
                    termino = nodo.termino,
                    tiempo_simulado_ms = self.reloj_ms,
                    "Líder registrado por el clúster"
                );
            }
        }
    }

    /// Todos los líderes vistos, por término. Raft exige a lo más uno por término.
    pub fn lideres_por_termino(&self) -> &BTreeMap<u64, BTreeSet<usize>> {
        &self.lideres
    }

    /// Líder vivo del término más alto.
    pub fn lider(&self) -> Option<usize> {
        self.nodos
            .iter()
            .filter(|n| n.es_lider() && self.red.viva(n.id))
            .max_by_key(|n| n.termino)
            .map(|n| n.id)
    }

    pub fn tumbar(&mut self, id: usize) {
        self.red.tumbar(id);

        tracing::warn!(
            nodo = id,
            tiempo_simulado_ms = self.reloj_ms,
            "Réplica caída"
        );
    }

    pub fn tumbar_lider(&mut self) -> Option<usize> {
        let lider = self.lider()?;
        self.tumbar(lider);
        Some(lider)
    }

    /// Vuelve una réplica caída: conserva término, voto y log (estado persistente).
    pub fn levantar(&mut self, id: usize) {
        self.red.levantar(id);
        self.nodos[id].reanudar(&mut self.azar);
    }

    pub fn particionar(&mut self, grupos: &[Vec<usize>]) {
        self.red.particionar(grupos);
    }

    pub fn sanar(&mut self) {
        self.red.sanar();
    }

    /// Índice confirmado más alto que conoce alguna réplica.
    pub fn confirmado(&self) -> usize {
        self.nodos.iter().map(|n| n.confirmado).max().unwrap_or(0)
    }

    /// El log confirmado. Por la seguridad de Raft es el mismo prefijo en toda réplica.
    pub fn log_confirmado(&self) -> Vec<Entrada> {
        let Some(nodo) = self.nodos.iter().max_by_key(|n| n.confirmado) else {
            return Vec::new();
        };
        nodo.log.rango(1, nodo.confirmado)
    }

    /// Entradas confirmadas desde la última llamada, para aplicarlas al estado de despacho.
    pub fn nuevas_confirmadas(&mut self) -> Vec<Entrada> {
        let log = self.log_confirmado();
        let nuevas = log.iter().skip(self.aplicado).cloned().collect();
        self.aplicado = log.len();
        nuevas
    }

    fn esta_confirmada(&self, c: Confirmacion) -> bool {
        self.nodos
            .iter()
            .any(|n| n.confirmado >= c.indice && n.log.termino_en(c.indice) == Some(c.termino))
    }

    /// Entrega el comando al líder y avanza el reloj hasta que la mayoría lo confirma.
    pub fn proponer(
        &mut self,
        comando: Comando,
        plazo_ms: u64,
    ) -> Result<Confirmacion, ErrorDeConsenso> {
        let limite = self.reloj_ms + plazo_ms;
        while self.reloj_ms < limite {
            let Some(lider) = self.lider() else {
                self.paso();
                continue;
            };
            let termino = self.nodos[lider].termino;
            let Some(indice) = self.nodos[lider].proponer(comando.clone()) else {
                self.paso();
                continue;
            };
            let sobres = self.nodos[lider].replicar_a_todos();
            self.red.enviar(sobres);
            let propuesta = Confirmacion { indice, termino };
            if let Some(hecha) = self.esperar(propuesta, lider, limite) {
                return Ok(hecha);
            }
        }
        Err(ErrorDeConsenso::SinMayoria(plazo_ms))
    }

    fn esperar(
        &mut self,
        propuesta: Confirmacion,
        lider: usize,
        limite: u64,
    ) -> Option<Confirmacion> {
        let hasta = limite.min(self.reloj_ms + REINTENTO_MS);
        while self.reloj_ms < hasta {
            self.paso();
            if self.esta_confirmada(propuesta) {
                return Some(propuesta);
            }
            let sigue = self.red.viva(lider) && self.nodos[lider].termino == propuesta.termino;
            if !sigue {
                return None;
            }
        }
        None
    }
}
