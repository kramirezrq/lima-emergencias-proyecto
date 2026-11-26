use crate::estado::Compartido;
use tauri::Manager;

pub fn solicitar(window: &tauri::Window, event: &tauri::WindowEvent) {
    if let tauri::WindowEvent::CloseRequested { api, .. } = event {
        api.prevent_close();
        let app = window.app_handle().clone();
        if !app.state::<Compartido>().iniciar_cierre() {
            return;
        }
        tauri::async_runtime::spawn(async move {
            let estado = app.state::<Compartido>();
            let mut n = estado.bloquear().await;
            n.cerrada = true;
            if let Some(s) = n.sesion.take() {
                if let Err(e) = s.cerrar().await {
                    eprintln!("retiro de sesión: {e}");
                }
            }
            drop(n);
            app.exit(0);
        });
    }
}
