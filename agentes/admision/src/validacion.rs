use crate::{ErrorAdmision, Llamada};
use lima_contratos::*;

pub(crate) fn incidente(
    llamada: &Llamada,
    borrador: IncidenteBorrador,
    ctx: &Contexto,
) -> Result<Incidente, ErrorAdmision> {
    ctx.doctrina.validar().map_err(|_| ErrorAdmision::Doctrina)?;
    let distrito = llamada.distrito.trim();
    if distrito.is_empty() || !ctx.mapa.zonas.iter().any(|z| z.distrito.eq_ignore_ascii_case(distrito)) {
        return Err(ErrorAdmision::Distrito);
    }
    let nodo = borrador.nodo.ok_or(ErrorAdmision::Nodo)?;
    if ctx.mapa.nodos.iter().filter(|n| n.id == nodo).count() != 1 {
        return Err(ErrorAdmision::Nodo);
    }
    if !(1..=5).contains(&borrador.gravedad)
        || borrador.via.trim().is_empty()
        || !(1..=ctx.doctrina.reglas.nivel_emergencia_max_simulado).contains(&borrador.nivel_emergencia)
    {
        return Err(ErrorAdmision::Datos);
    }
    Ok(Incidente {
        id: llamada.id.clone(),
        tipo: borrador.tipo,
        nodo,
        distrito: distrito.into(),
        gravedad: borrador.gravedad,
        nivel_emergencia: borrador.nivel_emergencia,
        codigo_incendio: None,
        triaje: None,
        heridos: borrador.heridos,
        demanda: Demanda::new(),
    })
}
