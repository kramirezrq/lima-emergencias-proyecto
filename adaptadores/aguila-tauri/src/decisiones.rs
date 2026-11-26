use crate::estado::{emitir, Compartido, Nucleo};
use lima_aguila_nucleo::{ActualizacionViva, Decision};
use lima_contratos::PlanId;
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
async fn decidir(app: AppHandle, n: &mut Nucleo, id: String, d: Decision) -> Resultado<ActualizacionViva> {
    recibido(&app, n.sesion().map_err(texto)?.decidir(&id, d).await.map_err(texto))
}
#[tauri::command]
pub async fn aprobar_plan(
    app: AppHandle,
    estado: State<'_, Compartido>,
    sesion_id: String,
    plan_id: u32,
) -> Resultado<ActualizacionViva> {
    decidir(app, &mut *estado.bloquear().await, sesion_id, Decision::Aprobar(PlanId(plan_id))).await
}
#[tauri::command]
pub async fn rechazar_plan(
    app: AppHandle,
    estado: State<'_, Compartido>,
    sesion_id: String,
    plan_id: u32,
    motivo: String,
) -> Resultado<ActualizacionViva> {
    decidir(app, &mut *estado.bloquear().await, sesion_id, Decision::Rechazar(PlanId(plan_id), motivo)).await
}
#[tauri::command]
pub async fn invalidar_plan(
    app: AppHandle,
    estado: State<'_, Compartido>,
    sesion_id: String,
    plan_id: u32,
    motivo: String,
) -> Resultado<ActualizacionViva> {
    decidir(app, &mut *estado.bloquear().await, sesion_id, Decision::Invalidar(PlanId(plan_id), motivo)).await
}
