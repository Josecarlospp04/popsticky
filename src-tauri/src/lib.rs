mod commands;
mod error;
mod model;
mod reminders;
mod store;
mod tray;
mod windows;
mod worker;

use std::path::PathBuf;

use tauri::{App, AppHandle, Emitter, Manager, RunEvent, Window, WindowEvent};
use tauri_plugin_autostart::MacosLauncher;

use model::Geometry;
use store::Store;

/// Argumento del inicio automático: arranca directo en la bandeja.
const HIDDEN_ARG: &str = "--hidden";

pub fn run() {
    tauri::Builder::default()
        // Debe registrarse primero: abrir la app otra vez muestra la que ya está corriendo.
        .plugin(tauri_plugin_single_instance::init(|app, _args, _cwd| {
            windows::show_main(app);
        }))
        .plugin(tauri_plugin_autostart::init(
            MacosLauncher::LaunchAgent,
            Some(vec![HIDDEN_ARG]),
        ))
        .invoke_handler(tauri::generate_handler![
            commands::get_notes,
            commands::get_note,
            commands::create_note,
            commands::update_note,
            commands::delete_note,
            commands::discard_if_blank,
            commands::open_float_note,
            commands::close_float_note,
            commands::get_settings,
            commands::save_settings,
            commands::dismiss_reminder,
            commands::snooze_reminder,
            commands::get_startup_warning,
        ])
        .setup(|app| setup(app).map_err(Into::into))
        .on_window_event(on_window_event)
        .build(tauri::generate_context!())
        .expect("no se pudo iniciar PopSticky")
        .run(on_run_event);
}

fn data_dir(app: &App) -> tauri::Result<PathBuf> {
    // Solo en desarrollo: permite probar sin tocar las notas reales.
    #[cfg(debug_assertions)]
    if let Some(dir) = std::env::var_os("POPSTICKY_DATA_DIR") {
        return Ok(dir.into());
    }
    app.path().app_data_dir()
}

fn setup(app: &App) -> error::Result<()> {
    app.manage(Store::load(&data_dir(app)?)?);
    app.manage(worker::AlertGate::default());
    tray::create(app)?;
    if !std::env::args().any(|a| a == HIDDEN_ARG) {
        windows::show_main(app.handle());
    }
    restore_floating(app.handle().clone());
    worker::spawn(app.handle().clone());
    Ok(())
}

/// Vuelve a abrir las notas que estaban flotando al salir.
fn restore_floating(app: AppHandle) {
    tauri::async_runtime::spawn(async move {
        let notes = app.state::<Store>().read(|d| {
            d.notes
                .iter()
                .filter(|n| n.floating)
                .cloned()
                .collect::<Vec<_>>()
        });
        for note in notes {
            if let Err(e) = windows::open_float(&app, &note, false) {
                eprintln!("no se pudo reabrir una nota flotante: {e}");
            }
        }
    });
}

fn on_window_event(window: &Window, event: &WindowEvent) {
    let label = window.label();
    let app = window.app_handle();
    match event {
        // La X oculta el panel; la app sigue en la bandeja.
        WindowEvent::CloseRequested { api, .. } if label == windows::MAIN => {
            api.prevent_close();
            if let Err(e) = window.hide() {
                eprintln!("no se pudo ocultar el panel: {e}");
            }
        }
        // Una alerta solo se cierra respondiéndola.
        WindowEvent::CloseRequested { api, .. } if label.starts_with(windows::ALERT_PREFIX) => {
            api.prevent_close();
        }
        WindowEvent::CloseRequested { api, .. } => {
            // La nota guarda lo último escrito y luego llama a `close_float_note`.
            if label.starts_with(windows::FLOAT_PREFIX) {
                api.prevent_close();
                if let Err(e) = app.emit_to(label, "float-close-requested", ()) {
                    eprintln!("no se pudo cerrar la nota flotante: {e}");
                }
            }
        }
        WindowEvent::Moved(_) | WindowEvent::Resized(_) => {
            if let Some(id) = label.strip_prefix(windows::FLOAT_PREFIX) {
                remember_geometry(window, id);
            }
        }
        WindowEvent::Destroyed if label.starts_with(windows::ALERT_PREFIX) => {
            worker::check_soon(app.clone());
        }
        _ => {}
    }
}

fn remember_geometry(window: &Window, id: &str) {
    // Mientras se crea y coloca, la ventana está oculta: esos movimientos no cuentan.
    if !window.is_visible().unwrap_or(false) || window.is_minimized().unwrap_or(false) {
        return;
    }
    if let (Ok(p), Ok(s)) = (window.outer_position(), window.inner_size()) {
        window.state::<Store>().set_geometry(
            id,
            Geometry {
                x: p.x,
                y: p.y,
                width: s.width,
                height: s.height,
            },
        );
    }
}

fn on_run_event(app: &AppHandle, event: RunEvent) {
    match event {
        RunEvent::Exit => {
            if let Err(e) = app.state::<Store>().flush() {
                eprintln!("no se pudieron guardar los últimos cambios: {e}");
            }
        }
        #[cfg(target_os = "macos")]
        RunEvent::Reopen { .. } => windows::show_main(app),
        _ => {}
    }
}
