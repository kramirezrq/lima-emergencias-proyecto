//! Simulador determinista: reloj virtual, cola ordenada de mensajes y registro completo.
//! No usa tokio; cada agente es una máquina de estados (trait `Agente`).

mod cercania;
mod comandante_simulado;
mod comparacion;
mod despachador_simulado;
mod escenario;
mod metricas;
mod motor;

pub use comandante_simulado::ComandanteSimulado;
pub use despachador_simulado::DespachadorSimulado;
pub use escenario::{verificar, ConfigClinica, Escenario, Esperado, Falla};
pub use motor::{ErrorDeSimulacion, Simulador};
pub use comparacion::{atender, resumir, Atencion, Llegada, Resumen};
pub use metricas::{tiempo_medio_s, tiempos_de_respuesta};
