use lima_contratos::IncidenteBorrador;

/// Convierte el JSON de la IA en un borrador de incidente.
pub fn extraer_borrador(respuesta_json: &str) -> Result<IncidenteBorrador, serde_json::Error> {
    if respuesta_json.len() > 16384 {
        return Err(serde_json::Error::io(std::io::Error::new(
            std::io::ErrorKind::InvalidData,
            "respuesta excesiva",
        )));
    }
    let datos: serde_json::Value = serde_json::from_str(respuesta_json)?;
    let permitidos = ["tipo", "via", "nodo", "gravedad", "nivel_emergencia", "heridos"];
    if datos.as_object().is_some_and(|o| o.keys().any(|k| !permitidos.contains(&k.as_str()))) {
        return Err(serde_json::Error::io(std::io::Error::new(
            std::io::ErrorKind::InvalidData,
            "campos no permitidos",
        )));
    }
    serde_json::from_value(datos)
}

/// Intenta obtener un borrador válido.
/// Máximo: 1 intento inicial + 2 reintentos.
pub fn extraer_con_reintentos<F>(mut solicitar_json: F) -> Result<IncidenteBorrador, String>
where
    F: FnMut() -> Result<String, String>,
{
    let mut ultimo_error = String::new();

    for _ in 0..3 {
        let respuesta = match solicitar_json() {
            Ok(json) => json,
            Err(error) => {
                ultimo_error = error;
                continue;
            }
        };

        match extraer_borrador(&respuesta) {
            Ok(borrador) => return Ok(borrador),
            Err(error) => ultimo_error = error.to_string(),
        }
    }

    Err(format!("No se obtuvo un JSON válido tras 3 intentos: {}", ultimo_error))
}

#[cfg(test)]
mod pruebas {
    use super::*;
    use lima_contratos::Tipo;

    #[test]
    fn json_valido_se_convierte_en_borrador() {
        let json = r#"{
            "tipo": "incendio",
            "via": "Av. Primavera",
            "nodo": 208,
            "gravedad": 4,
            "nivel_emergencia": 1,
            "heridos": 2
        }"#;

        let resultado = extraer_borrador(json).expect("El JSON debería ser válido");

        assert_eq!(resultado.tipo, Tipo::Incendio);
        assert_eq!(resultado.via, "Av. Primavera");
        assert!(resultado.nodo.is_some());
        assert_eq!(resultado.gravedad, 4);
        assert_eq!(resultado.heridos, 2);
    }

    #[test]
    fn json_invalido_devuelve_error() {
        let json = r#"{"tipo": "desconocido"}"#;

        let resultado = extraer_borrador(json);

        assert!(resultado.is_err());
    }

    #[test]
    fn reintenta_hasta_obtener_json_valido() {
        let mut intentos = 0;

        let resultado = extraer_con_reintentos(|| {
            intentos += 1;

            if intentos < 3 {
                Ok(r#"{"tipo":"desconocido"}"#.to_string())
            } else {
                Ok(r#"{
                    "tipo": "incendio",
                    "via": "Av. Primavera",
                    "nodo": 208,
                    "gravedad": 4,
                    "nivel_emergencia": 1,
                    "heridos": 2
                }"#
                .to_string())
            }
        })
        .expect("El tercer intento debería funcionar");

        assert_eq!(intentos, 3);
        assert_eq!(resultado.tipo, Tipo::Incendio);
    }
    #[test]
    fn se_detiene_despues_de_tres_intentos() {
        let mut intentos = 0;

        let resultado = extraer_con_reintentos(|| {
            intentos += 1;
            Ok(r#"{"tipo":"desconocido"}"#.to_string())
        });

        assert_eq!(intentos, 3);
        assert!(resultado.is_err());
    }
}
