//! Icono y menú de la bandeja del sistema.

use std::time::Duration;

use tauri::{
    App, AppHandle,
    menu::{Menu, MenuItem, PredefinedMenuItem},
    tray::{MouseButton, MouseButtonState, TrayIconBuilder, TrayIconEvent},
};

use crate::{commands, windows};

pub fn create(app: &App) -> tauri::Result<()> {
    let new = MenuItem::with_id(app, "new", "Nueva Nota Rápida", true, None::<&str>)?;
    let open = MenuItem::with_id(
        app,
        "open",
        "Abrir Panel / Configuración",
        true,
        None::<&str>,
    )?;
    let quit = MenuItem::with_id(app, "quit", "Salir por completo", true, None::<&str>)?;
    let separator = PredefinedMenuItem::separator(app)?;
    let menu = Menu::with_items(app, &[&new, &open, &separator, &quit])?;

    let mut tray = TrayIconBuilder::with_id("popsticky")
        .tooltip("PopSticky")
        .menu(&menu)
        // En Windows el clic izquierdo abre el panel; en macOS lo normal es ver el menú.
        .show_menu_on_left_click(cfg!(target_os = "macos"))
        .on_menu_event(|app, event| match event.id().as_ref() {
            "new" => quick_note(app),
            "open" => windows::show_main(app),
            "quit" => quit_soon(app),
            _ => {}
        })
        .on_tray_icon_event(|tray, event| {
            if cfg!(not(target_os = "macos"))
                && let TrayIconEvent::Click {
                    button: MouseButton::Left,
                    button_state: MouseButtonState::Up,
                    ..
                } = event
            {
                windows::show_main(tray.app_handle());
            }
        });
    if let Some(icon) = app.default_window_icon() {
        tray = tray.icon(icon.clone());
    }
    tray.build(app)?;
    Ok(())
}

/// El texto se guarda 300 ms después de la última tecla: se espera a que termine.
fn quit_soon(app: &AppHandle) {
    let app = app.clone();
    tauri::async_runtime::spawn(async move {
        tokio::time::sleep(Duration::from_millis(500)).await;
        app.exit(0);
    });
}

fn quick_note(app: &AppHandle) {
    let app = app.clone();
    tauri::async_runtime::spawn(async move {
        if let Err(e) = commands::quick_note(&app) {
            eprintln!("no se pudo crear la nota rápida: {e}");
        }
    });
}
