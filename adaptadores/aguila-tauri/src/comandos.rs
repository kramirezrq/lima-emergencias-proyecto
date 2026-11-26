//! IPC delgado: mismo puerto vivo probado por la CLI, sin lógica de negocio en Tauri.
use crate::estado::Compartido;
use lima_aguila_nucleo::{
    CapasDelMapa, ComparacionDeOrden, EstadoVivo, FichaDeEscenario, MetricasDeRespuesta, SesionViva,
    ValidacionDelMapa,
};
use lima_contratos::Doctrina;
use tauri::State;
type Resultado<T> = Result<T, String>;
fn texto(e: impl ToString) -> String {
    e.to_string()
}

#[tauri::command]
pub async fn listar_escenarios(estado: State<'_, Compartido>) -> Resultado<Vec<FichaDeEscenario>> {
    Ok(lima_aguila_nucleo::fichas_vivas(&estado.bloquear().await.catalogo))
}
#[tauri::command]
pub async fn cargar_escenario(estado: State<'_, Compartido>, nombre: String) -> Resultado<EstadoVivo> {
    let mut n = estado.bloquear().await;
    if n.cerrada {
        return Err("la aplicación está cerrando".into());
    }
    let escenario = lima_aguila_nucleo::buscar_vivo(&n.catalogo, &nombre).map_err(texto)?;
    let nueva = SesionViva::nueva(escenario, &n.datos).await.map_err(texto)?;
    if let Some(anterior) = n.sesion.replace(nueva) {
        anterior.cerrar().await.map_err(texto)?;
    }
    Ok(n.sesion().map_err(texto)?.estado())
}
#[tauri::command]
pub async fn sesion_actual(estado: State<'_, Compartido>) -> Resultado<Option<EstadoVivo>> {
    Ok(estado.bloquear().await.sesion.as_ref().map(SesionViva::estado))
}
#[tauri::command]
pub async fn obtener_mapa(estado: State<'_, Compartido>) -> Resultado<CapasDelMapa> {
    Ok(lima_aguila_nucleo::capas_del_mapa(&estado.bloquear().await.datos.mapa_surco))
}
#[tauri::command]
pub async fn obtener_doctrina(estado: State<'_, Compartido>) -> Resultado<Doctrina> {
    Ok(estado.bloquear().await.datos.doctrina.clone())
}
#[tauri::command]
pub async fn validar_mapa(estado: State<'_, Compartido>) -> Resultado<ValidacionDelMapa> {
    Ok(lima_aguila_nucleo::validar_mapa(&estado.bloquear().await.datos.mapa_surco))
}
#[tauri::command]
pub async fn metricas(estado: State<'_, Compartido>) -> Resultado<MetricasDeRespuesta> {
    Ok(lima_aguila_nucleo::metricas_de(estado.bloquear().await.sesion().map_err(texto)?.registro()))
}
#[tauri::command]
pub async fn comparar_orden(
    estado: State<'_, Compartido>,
    escenario: String,
    unidades: usize,
    servicio_s: f64,
) -> Resultado<ComparacionDeOrden> {
    let n = estado.bloquear().await;
    let e = lima_aguila_nucleo::buscar_vivo(&n.catalogo, &escenario).map_err(texto)?;
    lima_aguila_nucleo::comparar_orden(&lima_aguila_nucleo::llegadas_de(&e), unidades, servicio_s)
        .map_err(texto)
}
