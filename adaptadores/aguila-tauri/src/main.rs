//! Shell de escritorio de Águila. Cero lógica de negocio: cada comando delega en `lima-aguila-nucleo`.

// En Windows, la versión release no abre una consola junto a la ventana.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod cierre;
mod comandos;
mod control;
mod decisiones;
mod estado;
mod reloj;

use estado::Compartido;

fn main() {
    let compartido = match Compartido::nuevo() {
        Ok(c) => c,
        Err(e) => {
            eprintln!("Águila no pudo cargar los datos del Hito 0: {e}");
            std::process::exit(1);
        }
    };
    tauri::Builder::default()
        .manage(compartido)
        .setup(|app| {
            reloj::arrancar(app.handle().clone());
            Ok(())
        })
        .on_window_event(cierre::solicitar)
        .invoke_handler(tauri::generate_handler![
            comandos::listar_escenarios,
            comandos::cargar_escenario,
            comandos::sesion_actual,
            control::cerrar_sesion,
            control::iniciar,
            control::pausar,
            control::avanzar,
            control::reiniciar,
            control::fijar_velocidad,
            decisiones::aprobar_plan,
            decisiones::rechazar_plan,
            decisiones::invalidar_plan,
            comandos::obtener_mapa,
            comandos::obtener_doctrina,
            comandos::validar_mapa,
            comandos::metricas,
            comandos::comparar_orden,
        ])
        .run(tauri::generate_context!())
        .unwrap_or_else(|e| eprintln!("error al ejecutar Águila: {e}"));
}
