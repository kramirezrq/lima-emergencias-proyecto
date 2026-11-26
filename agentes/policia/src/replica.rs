//! Vista de réplica de publicaciones propias de Policía. Transporte local, no consenso Raft.
use lima_contratos::{Agente, AgenteId, Contexto, Evento, Mensaje, NodoId, UnidadId};
use std::collections::BTreeMap;

#[derive(Clone, Debug, PartialEq)]
pub struct PosicionReplicada {
    pub t: f64,
    pub nodo: NodoId,
    pub restante_m: f64,
}
#[derive(Clone, Debug, PartialEq)]
pub struct AveriaReplicada {
    pub t: f64,
    pub causa: String,
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct EstadoPatrullaReplicado {
    pub posicion: Option<PosicionReplicada>,
    pub averia: Option<AveriaReplicada>,
}
#[derive(Debug, thiserror::Error, PartialEq)]
pub enum ErrorReplicaPolicial {
    #[error("identidad de réplica vacía, inválida o reservada al productor")]
    Identidad,
    #[error("sólo se replican publicaciones del origen lógico policia")]
    Origen,
    #[error("datos de publicación inválidos")]
    Datos,
    #[error("dos valores distintos de la misma publicación en el mismo instante")]
    Conflicto,
}

/// Observador sin patrullas propias: aplica publicaciones, nunca las reemite.
/// El origen es la identidad lógica del bus del curso, NO una firma criptográfica.
pub struct ReplicaPolicial {
    pub(crate) nombre: String,
    pub(crate) estado: BTreeMap<UnidadId, EstadoPatrullaReplicado>,
    pub(crate) aplicadas: usize,
}
impl ReplicaPolicial {
    pub fn nueva(nombre: &str) -> Result<Self, ErrorReplicaPolicial> {
        if nombre.is_empty()
            || nombre == "policia"
            || nombre.len() > 128
            || !nombre.chars().all(|c| c.is_ascii_alphanumeric() || matches!(c, '-' | '_' | ':'))
        {
            return Err(ErrorReplicaPolicial::Identidad);
        }
        Ok(Self { nombre: nombre.into(), estado: BTreeMap::new(), aplicadas: 0 })
    }
    pub fn estado(&self) -> &BTreeMap<UnidadId, EstadoPatrullaReplicado> {
        &self.estado
    }
    pub fn aplicadas(&self) -> usize {
        self.aplicadas
    }
}
impl Agente for ReplicaPolicial {
    fn id(&self) -> AgenteId {
        AgenteId::nuevo(&self.nombre)
    }
    fn escucha(&self, e: &Evento) -> bool {
        matches!(e, Evento::UnidadEn { .. } | Evento::UnidadAveriada { .. })
    }
    fn manejar(&mut self, m: &Mensaje, ctx: &Contexto) -> Vec<Evento> {
        if let Err(error) = self.aplicar(m, ctx.mapa) {
            tracing::warn!(replica = %self.nombre, %error, "publicación no aplicada");
        }
        Vec::new()
    }
}
