//! Resolucion de un lugar dicho por radio a un nodo del mapa. La hace el codigo, no el modelo.
use lima_contratos::{MapaDeLima, NodoId};

/// Palabras que no distinguen un lugar de otro.
const VACIAS: [&str; 9] = ["av", "avenida", "calle", "jr", "jiron", "psje", "pasaje", "la", "el"];

/// Minusculas, sin tildes ni signos, sin palabras vacias.
fn normalizar(texto: &str) -> Vec<String> {
    let limpio: String = texto
        .to_lowercase()
        .chars()
        .map(|c| match c {
            'á' => 'a',
            'é' => 'e',
            'í' => 'i',
            'ó' => 'o',
            'ú' | 'ü' => 'u',
            c if c.is_alphanumeric() => c,
            _ => ' ',
        })
        .collect();
    limpio.split_whitespace().filter(|p| !VACIAS.contains(p)).map(str::to_string).collect()
}

/// Verdadero si todas las palabras buscadas aparecen, en orden y seguidas, dentro del nombre.
fn contiene(nombre: &[String], buscado: &[String]) -> bool {
    !buscado.is_empty() && nombre.windows(buscado.len()).any(|tramo| tramo == buscado)
}

/// Devuelve el nodo cuyo nombre coincide con el lugar. Primero busca el nombre exacto; si no,
/// un nombre que contenga el lugar. Ante varios candidatos gana el de menor id: el mismo texto
/// da siempre el mismo nodo. Sin coincidencia devuelve None.
pub fn resolver(mapa: &MapaDeLima, lugar: &str) -> Option<NodoId> {
    let buscado = normalizar(lugar);
    if buscado.is_empty() {
        return None;
    }
    let nombres: Vec<(NodoId, Vec<String>)> =
        mapa.nodos.iter().map(|n| (n.id, normalizar(&n.nombre))).collect();
    let exacto = nombres.iter().filter(|(_, nombre)| *nombre == buscado).map(|(id, _)| *id).min();
    exacto.or_else(|| {
        nombres.iter().filter(|(_, nombre)| contiene(nombre, &buscado)).map(|(id, _)| *id).min()
    })
}

// Pruebas del propio archivo: el mismo texto da siempre el mismo nodo.
#[cfg(test)]
mod pruebas {
    use super::*;

    /// Carga el mapa de ejemplo del curso.
    fn mapa() -> MapaDeLima {
        MapaDeLima::desde_json(include_str!("../../../datos/mapa_ejemplo.json")).expect("mapa valido")
    }

    /// Repetir la busqueda, o cambiar mayusculas y abreviaturas, da el mismo nodo.
    #[test]
    fn el_mismo_texto_da_siempre_el_mismo_nodo() {
        let mapa = mapa();
        // Hay dos nodos sobre Benavides (6 y 7): gana el de menor id, siempre.
        for _ in 0..3 {
            assert_eq!(resolver(&mapa, "Av. Benavides"), Some(NodoId(6)));
        }
        assert_eq!(resolver(&mapa, "avenida BENAVIDES"), Some(NodoId(6)));
    }

    /// El nombre exacto gana al parcial; un lugar que no esta en el mapa o un texto vacio no dan nodo.
    #[test]
    fn el_nombre_exacto_gana_y_lo_desconocido_queda_vacio() {
        let mapa = mapa();
        assert_eq!(resolver(&mapa, "Av. Benavides 2"), Some(NodoId(7)));
        assert_eq!(resolver(&mapa, "Jockey Plaza"), Some(NodoId(3)));
        assert_eq!(resolver(&mapa, "clinica norte"), Some(NodoId(8)));
        assert_eq!(resolver(&mapa, "Av. Javier Prado"), None);
        assert_eq!(resolver(&mapa, "  "), None);
    }

    /// Con dos nodos de igual nombre gana el de menor id, sin importar el orden en el mapa.
    #[test]
    fn con_dos_nodos_del_mismo_nombre_gana_el_de_menor_id() {
        let mut mapa = mapa();
        let mut repetido = mapa.nodos[3].clone();
        repetido.id = NodoId(99);
        mapa.nodos.insert(0, repetido);
        assert_eq!(resolver(&mapa, "Jockey Plaza"), Some(NodoId(3)));
    }
}
