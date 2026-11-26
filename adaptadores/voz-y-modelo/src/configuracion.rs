use lima_contratos::ErrorDeContrato;
use std::env::VarError;

pub(crate) fn formato_json(valor: Result<String, VarError>) -> Result<bool, ErrorDeContrato> {
    match valor.as_deref() {
        Ok("servidor") | Err(VarError::NotPresent) => Ok(true),
        Ok("prompt") => Ok(false),
        _ => Err(ErrorDeContrato::Servicio("RADIO_FORMATO_JSON debe ser servidor o prompt".into())),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn configuracion_explicita_sin_perder_el_defecto_ni_aceptar_errores() {
        assert!(formato_json(Err(VarError::NotPresent)).unwrap());
        assert!(formato_json(Ok("servidor".into())).unwrap());
        assert!(!formato_json(Ok("prompt".into())).unwrap());
        assert!(formato_json(Ok("promtp".into())).is_err());
        assert!(formato_json(Ok(String::new())).is_err());
    }
}
