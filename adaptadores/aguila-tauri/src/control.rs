use crate::estado::{emitir, Compartido};
use lima_aguila_nucleo::{ActualizacionViva, EstadoVivo};
use tauri::{AppHandle, State};
type Resultado<T> = Result<T, String>;
fn texto(e: impl ToString) -> String {
    e.to_string()
}
fn recibido(app: &AppHandle, r: Resultado<ActualizacionViva>) -> Resultado<ActualizacionViva> {
    let p = r?;
    emitir(app, &p)?;
    Ok(p)
}
#[tauri::command]
pub async fn iniciar(
    app: AppHandle,
    estado: State<'_, Compartido>,
    sesion_id: String,
) -> Resultado<ActualizacionViva> {
    let mut n = estado.bloquear().await;
    recibido(&app, n.sesion().map_err(texto)?.iniciar(&sesion_id).map_err(texto))
}
#[tauri::command]
pub async fn pausar(
    app: AppHandle,
    estado: State<'_, Compartido>,
    sesion_id: String,
) -> Resultado<ActualizacionViva> {
    let mut n = estado.bloquear().await;
    recibido(&app, n.sesion().map_err(texto)?.pausar(&sesion_id).map_err(texto))
}
#[tauri::command]
pub async fn avanzar(
    app: AppHandle,
    estado: State<'_, Compartido>,
    sesion_id: String,
    dt: f64,
) -> Resultado<ActualizacionViva> {
    let mut n = estado.bloquear().await;
    recibido(&app, n.sesion().map_err(texto)?.avanzar(&sesion_id, dt).await.map_err(texto))
}
#[tauri::command]
pub async fn fijar_velocidad(
    app: AppHandle,
    estado: State<'_, Compartido>,
    sesion_id: String,
    velocidad: f64,
) -> Resultado<ActualizacionViva> {
    let mut n = estado.bloquear().await;
    recibido(&app, n.sesion().map_err(texto)?.fijar_velocidad(&sesion_id, velocidad).map_err(texto))
}
#[tauri::command]
pub async fn reiniciar(estado: State<'_, Compartido>, sesion_id: String) -> Resultado<EstadoVivo> {
    let mut n = estado.bloquear().await;
    let s = n.sesion().map_err(texto)?;
    s.reiniciar(&sesion_id).await.map_err(texto)?;
    Ok(s.estado())
}
#[tauri::command]
pub async fn cerrar_sesion(estado: State<'_, Compartido>, sesion_id: String) -> Resultado<()> {
    let mut n = estado.bloquear().await;
    if n.sesion().map_err(texto)?.id() != sesion_id {
        return Err("sesión antigua".into());
    }
    if let Some(s) = n.sesion.take() {
        s.cerrar().await.map_err(texto)?;
    }
    Ok(())
}
