use serde::{Deserialize, Serialize};
use std::fmt;

macro_rules! id_texto {
    ($($nombre:ident),*) => {$(
        #[derive(Debug, Clone, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
        #[serde(transparent)]
        pub struct $nombre(pub String);

        impl $nombre {
            pub fn nuevo(valor: &str) -> Self { Self(valor.to_string()) }
        }

        impl fmt::Display for $nombre {
            fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result { write!(f, "{}", self.0) }
        }
    )*};
}

macro_rules! id_numero {
    ($($nombre:ident),*) => {$(
        #[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
        #[serde(transparent)]
        pub struct $nombre(pub u32);
    )*};
}

id_texto!(IncidenteId, UnidadId, ClinicaId, CamaId, AgenteId);
id_numero!(NodoId, AristaId, PlanId, ZonaId);
