//! Reloj del mismo dueño de sesión; no crea un runtime ni agentes por clic.
use crate::estado::{emitir, Compartido};
use std::time::{Duration, Instant};
use tauri::{AppHandle, Emitter, Manager};

pub fn arrancar(app: AppHandle) {
    tauri::async_runtime::spawn(async move {
        let mut anterior = Instant::now();
        loop {
            tokio::time::sleep(Duration::from_millis(100)).await;
            let ahora = Instant::now();
            let dt = ahora.duration_since(anterior).as_secs_f64();
            anterior = ahora;
            let estado = app.state::<Compartido>();
            if estado.cerrando() {
                break;
            }
            let mut n = estado.bloquear().await;
            let Some(s) = n.sesion.as_mut() else { continue };
            match s.tic(dt).await {
                Ok(Some(p)) => {
                    if let Err(error) = emitir(&app, &p) {
                        let _ = s.pausar(&p.sesion_id);
                        let _ = app
                            .emit("aguila://error", serde_json::json!({"sesion_id":s.id(), "error":error}));
                    }
                }
                Ok(None) => {}
                Err(e) => {
                    let _ = app.emit(
                        "aguila://error",
                        serde_json::json!({"sesion_id":s.id(), "error":e.to_string()}),
                    );
                }
            }
        }
    });
}
