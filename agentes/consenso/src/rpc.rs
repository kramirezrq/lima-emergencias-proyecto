//! Mensajes internos de Raft entre réplicas. No viajan por el bus de dominio.
use crate::log::Entrada;

#[derive(Debug, Clone, PartialEq)]
pub enum Rpc {
    SolicitudVoto {
        termino: u64,
        ultimo_indice: usize,
        ultimo_termino: u64,
    },
    Voto {
        termino: u64,
        concedido: bool,
    },
    /// AppendEntries del paper. Sin entradas es un latido (heartbeat).
    Agregar {
        termino: u64,
        previo: usize,
        termino_previo: u64,
        entradas: Vec<Entrada>,
        confirmado: usize,
    },
    RespuestaAgregar {
        termino: u64,
        exito: bool,
        coincide: usize,
    },
}

impl Rpc {
    pub fn termino(&self) -> u64 {
        match self {
            Rpc::SolicitudVoto { termino, .. }
            | Rpc::Voto { termino, .. }
            | Rpc::Agregar { termino, .. }
            | Rpc::RespuestaAgregar { termino, .. } => *termino,
        }
    }
}

/// Un RPC en tránsito de una réplica a otra.
#[derive(Debug, Clone, PartialEq)]
pub struct Sobre {
    pub de: usize,
    pub para: usize,
    pub rpc: Rpc,
}

/// Generador pseudoaleatorio con semilla (xorshift64): misma semilla, misma ejecución.
#[derive(Debug, Clone)]
pub struct Azar(u64);

impl Azar {
    pub fn con_semilla(semilla: u64) -> Self {
        Self(semilla.max(1))
    }

    pub fn siguiente(&mut self) -> u64 {
        let mut x = self.0;
        x ^= x << 13;
        x ^= x >> 7;
        x ^= x << 17;
        self.0 = x;
        x
    }

    /// Entero en `[min, max)`.
    pub fn entre(&mut self, min: u64, max: u64) -> u64 {
        min + self.siguiente() % (max - min).max(1)
    }

    pub fn probabilidad(&mut self, p: f64) -> bool {
        (self.siguiente() % 10_000) as f64 / 10_000.0 < p
    }
}
