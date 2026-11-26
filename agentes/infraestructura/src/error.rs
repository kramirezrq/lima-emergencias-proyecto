use thiserror::Error;

/// Todo lo que puede salir mal al tocar el estado de las calles.
#[derive(Debug, Error, Clone, PartialEq)]
pub enum ErrorDeCalles {
    #[error("la arista {0} no existe en el mapa")]
    AristaInexistente(u32),
    #[error("la arista {0} no estaba cerrada")]
    NoEstabaCerrada(u32),
    #[error(
        "duración de cierre inválida: {0} s (debe ser finita y mayor que cero; sin duración el cierre es indefinido)"
    )]
    DuracionInvalida(f64),
    #[error("factor de peso inválido: {0} (debe ser finito y mayor o igual que 1)")]
    FactorInvalido(f64),
    #[error("CalleCerrada de la arista {0} sin OrdenCierre previa")]
    CierreSinOrden(u32),
    #[error("CalleCerrada de la arista {0}, que ya estaba cerrada")]
    CierreDuplicado(u32),
    #[error("CalleReabierta de la arista {0} sin un cierre vigente")]
    ReaperturaSinCierre(u32),
}
