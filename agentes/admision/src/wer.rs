
use std::collections::HashMap;
use strsim::levenshtein;

/// Separa el texto en palabras y normaliza mayúsculas
/// y signos de puntuación.
fn separar_palabras(texto: &str) -> Vec<String> {
    texto.to_lowercase()
        .split(|c: char| !c.is_alphanumeric())
        .filter(|p| !p.is_empty())
        .map(String::from)
        .collect()
}

/// Asigna un símbolo único a cada palabra distinta.
/// Así strsim compara palabras en vez de caracteres.
fn codificar(
    palabras: &[String],
    diccionario: &mut HashMap<String, char>,
) -> Result<String, String> {
    let mut resultado = String::new();

    for palabra in palabras {
        let simbolo = if let Some(&c) = diccionario.get(palabra) {
            c
        } else {
            if diccionario.len() >= 6400 {
                return Err("Demasiadas palabras distintas".into());
            }

            let codigo = 0xE000 + diccionario.len() as u32;
            let c = char::from_u32(codigo)
                .ok_or("Error al codificar palabra")?;

            diccionario.insert(palabra.clone(), c);
            c
        };

        resultado.push(simbolo);
    }

    Ok(resultado)
}

/// Calcula el porcentaje de error de palabras.
/// Devuelve un número entre 0 y 100 o superior.
pub fn calcular_wer(
    referencia: &str,
    transcripcion: &str,
) -> Result<f64, String> {
    let original = separar_palabras(referencia);
    let obtenido = separar_palabras(transcripcion);

    if original.is_empty() {
        return Err("La referencia no puede estar vacía".into());
    }

    let mut diccionario = HashMap::new();

    let a = codificar(&original, &mut diccionario)?;
    let b = codificar(&obtenido, &mut diccionario)?;

    let errores = levenshtein(&a, &b);

    Ok(errores as f64 / original.len() as f64 * 100.0)
}

#[cfg(test)]
mod pruebas {
    use super::*;

    #[test]
    fn transcripcion_perfecta() {
        let resultado = calcular_wer(
            "Hay un incendio en Lima",
            "Hay un incendio en Lima"
        ).unwrap();

        assert_eq!(resultado, 0.0);
    }

    #[test]
    fn una_palabra_equivocada() {
        let resultado = calcular_wer(
            "Hay un incendio en Lima",
            "Hay un accidente en Lima"
        ).unwrap();

        assert_eq!(resultado, 20.0);
    }

    #[test]
    fn ignora_mayusculas_y_puntuacion() {
        let resultado = calcular_wer(
            "¡Hay un incendio!",
            "hay un incendio"
        ).unwrap();

        assert_eq!(resultado, 0.0);
    }
}
