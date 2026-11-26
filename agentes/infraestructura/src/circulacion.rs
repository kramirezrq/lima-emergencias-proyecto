//! Quién puede pasar por una calle cerrada. Ambulancias y bomberos están exceptuados de los
//! cierres; policía y serenazgo no.
//!
//! La ruta más rápida para cada tipo de unidad la calcula cada agente con su propio A*. Las pruebas
//! la comparan con `petgraph::algo::astar`, que según las reglas del curso solo vive en las pruebas.
use crate::red_vial::RedVial;
use lima_contratos::{AristaId, TipoUnidad};

/// `true` si ese tipo de unidad circula aunque la calle esté cerrada.
pub fn exceptuada(tipo: TipoUnidad) -> bool {
    matches!(tipo, TipoUnidad::Ambulancia | TipoUnidad::Bomberos)
}

impl RedVial {
    /// `false` si la arista no existe, o si está cerrada y la unidad no está exceptuada.
    pub fn transitable_para(&self, arista: AristaId, tipo: TipoUnidad) -> bool {
        self.calle(arista).is_ok_and(|c| exceptuada(tipo) || !c.esta_cerrada())
    }
}
