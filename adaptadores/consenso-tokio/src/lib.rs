//! E7 · Hito 4: Raft concurrente sobre tokio.
//!
//! Cada réplica es una tarea con su buzón (`mpsc`); un enrutador hace de red y aplica
//! caídas y particiones. La lógica de Raft es la misma `NodoRaft` del agente
//! (`agentes/consenso`), así que lo probado en el simulador vale aquí.
//!
//! ```text
//! ClusterTokio ──Proponer──▶ réplica líder ──Sobre──▶ enrutador ──Rpc──▶ réplicas
//!      ▲                          │                       ▲
//!      └──── watch<Vista> ◀───────┘        Control (caer, partir) ─┘
//! ```
pub mod cluster;
pub mod enrutador;
pub mod replica;

pub use cluster::ClusterTokio;
pub use enrutador::Control;
pub use replica::{Vista, PASO};
