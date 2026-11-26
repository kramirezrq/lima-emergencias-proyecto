//! Reconocimiento literal conservador. Si la forma no está cubierta se pide repetir.
use std::collections::BTreeSet;

fn numero(token: &str) -> Option<u16> {
    let token = token.trim_matches(|c: char| matches!(c, '.' | ',' | ':' | ';' | '!' | '?'));
    if token.chars().all(|c| c.is_ascii_digit()) && !token.is_empty() {
        return token.parse().ok().filter(|n| (1..=9999).contains(n));
    }
    Some(match token {
        "uno" | "una" | "un" => 1,
        "dos" => 2,
        "tres" => 3,
        "cuatro" => 4,
        "cinco" => 5,
        "seis" => 6,
        "siete" => 7,
        "ocho" => 8,
        "nueve" => 9,
        "diez" => 10,
        "once" => 11,
        "doce" => 12,
        "trece" => 13,
        "catorce" => 14,
        "quince" => 15,
        "dieciseis" => 16,
        "diecisiete" => 17,
        "dieciocho" => 18,
        "diecinueve" => 19,
        "veinte" => 20,
        "veintiuno" => 21,
        "veintidos" => 22,
        "veintitres" => 23,
        "veinticuatro" => 24,
        "veinticinco" => 25,
        "veintiseis" => 26,
        "veintisiete" => 27,
        "veintiocho" => 28,
        "veintinueve" => 29,
        "treinta" => 30,
        "cuarenta" => 40,
        "cincuenta" => 50,
        "sesenta" => 60,
        "setenta" => 70,
        "ochenta" => 80,
        "noventa" => 90,
        "cien" => 100,
        _ => return None,
    })
}

pub(crate) fn inequivoca(texto: &str) -> Option<u16> {
    let normal: String = texto
        .to_lowercase()
        .chars()
        .map(|c| match c {
            'á' => 'a',
            'é' => 'e',
            'í' => 'i',
            'ó' => 'o',
            'ú' | 'ü' => 'u',
            c if c.is_alphanumeric() || matches!(c, '.' | ',' | '-' | '+') => c,
            _ => ' ',
        })
        .collect();
    let palabras: Vec<_> = normal.split_whitespace().collect();
    if palabras.iter().any(|p| {
        matches!(p.trim_matches(|c: char| !c.is_alphanumeric()), "creo" | "quizas" | "quiza" | "posiblemente")
    }) || normal.contains("no estoy seguro")
        || normal.contains("no se la cuadra")
        || normal.contains("no recuerdo")
        || normal.contains("tal vez")
        || normal.contains("no se si")
        || normal.contains("no se en que")
    {
        return None;
    }
    let mut candidatos = BTreeSet::new();
    for (i, palabra) in palabras.iter().enumerate() {
        let marca = palabra.trim_matches(|c: char| !c.is_alphanumeric());
        if !matches!(marca, "cuadra" | "cuadras" | "cdra") {
            continue;
        }
        let mut j = i + 1;
        while palabras.get(j).is_some_and(|p| matches!(*p, "numero" | "nro" | "n")) {
            j += 1;
        }
        let mut n = numero(palabras.get(j)?)?;
        j += 1;
        if (20..100).contains(&n) && n % 10 == 0 && palabras.get(j) == Some(&"y") {
            let unidad = numero(palabras.get(j + 1)?)?;
            if !(1..=9).contains(&unidad) {
                return None;
            }
            n += unidad;
            j += 2;
        }
        if palabras.get(j).is_some_and(|p| matches!(*p, "o" | "u" | "y")) {
            return None;
        }
        let fin_frase =
            palabras.get(j.saturating_sub(1)).is_some_and(|p| p.ends_with(',') || p.ends_with('.'));
        if !fin_frase && palabras.get(j).is_some_and(|p| numero(p).is_some()) {
            return None;
        }
        candidatos.insert(n);
    }
    if candidatos.len() == 1 {
        candidatos.first().copied()
    } else {
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn digitos_y_palabras_explicitos() {
        for (texto, n) in [
            ("cuadra 2, Surco", 2),
            ("cuadra dos, Surco", 2),
            ("cuadra veintidós", 22),
            ("cuadra treinta y dos", 32),
            ("cuadra 418", 418),
        ] {
            assert_eq!(inequivoca(texto), Some(n), "{texto}");
        }
    }
    #[test]
    fn no_repara_palabras_de_asr_o_ausencia() {
        for texto in [
            "avenida Primavera Cuadramos Surco",
            "cuadra Moze",
            "dos heridos en Primavera",
            "cuadra",
            "cuadra 2.5",
            "cuadra 2,5",
            "cuadra -2",
            "cuadra 2 / 3",
        ] {
            assert_eq!(inequivoca(texto), None, "{texto}");
        }
    }
    #[test]
    fn alternativas_y_duda_piden_repetir() {
        for texto in [
            "cuadra dos o tres",
            "cuadra 2 y 3",
            "cuadra dos, cuadra tres",
            "creo que cuadra dos",
            "cuadra dos no estoy seguro",
        ] {
            assert_eq!(inequivoca(texto), None, "{texto}");
        }
    }
    #[test]
    fn no_toma_heridos_como_numero_de_cuadra() {
        assert_eq!(inequivoca("Hay dos heridos en Av. Primavera sin cuadra"), None);
        assert_eq!(inequivoca("Av. Primavera cuadra dos, tres heridos"), Some(2));
    }
}
