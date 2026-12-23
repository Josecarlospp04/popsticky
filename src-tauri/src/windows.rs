//! Creación y control de ventanas.
//!
//! En Windows, crear una ventana desde un comando síncrono o un manejador de eventos bloquea
//! la app (https://github.com/tauri-apps/wry/issues/583). Por eso `open_*` se llama siempre
//! desde comandos `async` o tareas del runtime.

use tauri::{
    AppHandle, LogicalSize, Manager, PhysicalPosition, PhysicalSize, UserAttentionType, WebviewUrl,
    WebviewWindow, WebviewWindowBuilder, window::Color,
};

use crate::{
    error::Result,
    model::{Geometry, Note},
};

pub const MAIN: &str = "main";
pub const FLOAT_PREFIX: &str = "float-";
pub const ALERT_PREFIX: &str = "alert-";

const ALERT_SIZE: LogicalSize<f64> = LogicalSize::new(480.0, 440.0);
const FLOAT_SIZE: LogicalSize<f64> = LogicalSize::new(280.0, 280.0);

pub fn float_label(id: &str) -> String {
    format!("{FLOAT_PREFIX}{id}")
}

pub fn alert_label(id: &str) -> String {
    format!("{ALERT_PREFIX}{id}")
}

fn background(note: &Note) -> Color {
    let (r, g, b) = note.color.rgb();
    Color(r, g, b, 255)
}

fn reveal(window: &WebviewWindow) -> tauri::Result<()> {
    window.unminimize()?;
    window.show()?;
    window.set_focus()
}

pub fn show_main(app: &AppHandle) {
    if let Some(window) = app.get_webview_window(MAIN)
        && let Err(e) = reveal(&window)
    {
        eprintln!("no se pudo mostrar el panel: {e}");
    }
}

pub fn open_float(app: &AppHandle, note: &Note, focus: bool) -> Result<()> {
    if let Some(window) = app.get_webview_window(&float_label(&note.id)) {
        reveal(&window)?;
        return Ok(());
    }
    let window = WebviewWindowBuilder::new(app, float_label(&note.id), WebviewUrl::default())
        .title("PopSticky")
        .inner_size(FLOAT_SIZE.width, FLOAT_SIZE.height)
        .min_inner_size(220.0, 160.0)
        .decorations(false)
        .maximizable(false)
        .skip_taskbar(true)
        .always_on_top(note.pinned)
        .background_color(background(note))
        .visible(false)
        .focused(focus)
        .build()?;
    if let Some(g) = note.geometry.filter(|g| is_reachable(app, g)) {
        // Primero la posición: al pasar a un monitor con otra escala, Windows reajusta el tamaño.
        window.set_position(PhysicalPosition::new(g.x, g.y))?;
        window.set_size(PhysicalSize::new(g.width, g.height))?;
    }
    window.show()?;
    if focus {
        window.set_focus()?;
    }
    Ok(())
}

/// La barra superior de la nota debe caer dentro de algún monitor conectado.
fn is_reachable(app: &AppHandle, g: &Geometry) -> bool {
    let (x, y) = (i64::from(g.x) + i64::from(g.width) / 2, i64::from(g.y) + 10);
    app.available_monitors().is_ok_and(|monitors| {
        monitors.iter().any(|m| {
            let (p, s) = (m.position(), m.size());
            let (left, top) = (i64::from(p.x), i64::from(p.y));
            (left..left + i64::from(s.width)).contains(&x)
                && (top..top + i64::from(s.height)).contains(&y)
        })
    })
}

/// Ventana emergente: centrada en el monitor principal, encima de todo y con el foco.
pub fn open_alert(app: &AppHandle, note: &Note) -> Result<()> {
    let window = WebviewWindowBuilder::new(app, alert_label(&note.id), WebviewUrl::default())
        .title("Recordatorio de PopSticky")
        .inner_size(ALERT_SIZE.width, ALERT_SIZE.height)
        .center()
        .decorations(false)
        .resizable(false)
        .minimizable(false)
        .maximizable(false)
        .always_on_top(true)
        .visible_on_all_workspaces(true)
        .background_color(background(note))
        .visible(false)
        .build()?;
    // `.center()` usa el monitor donde nace la ventana, que puede no ser el principal.
    if let Some(monitor) = app.primary_monitor()? {
        let size = ALERT_SIZE.to_physical::<i32>(monitor.scale_factor());
        let (origin, area) = (monitor.position(), monitor.size());
        window.set_position(PhysicalPosition::new(
            origin.x + (area.width as i32 - size.width) / 2,
            origin.y + (area.height as i32 - size.height) / 2,
        ))?;
    }
    window.show()?;
    window.set_always_on_top(true)?;
    window.set_focus()?;
    // Si Windows no cede el foco, al menos parpadea en la barra de tareas.
    window.request_user_attention(Some(UserAttentionType::Critical))?;
    Ok(())
}

pub fn alert_window(app: &AppHandle) -> Option<WebviewWindow> {
    app.webview_windows()
        .into_iter()
        .find_map(|(label, w)| label.starts_with(ALERT_PREFIX).then_some(w))
}

/// Cierra sin pasar por `CloseRequested`, que en las alertas está bloqueado.
pub fn destroy(app: &AppHandle, label: &str) -> Result<()> {
    if let Some(window) = app.get_webview_window(label) {
        window.destroy()?;
    }
    Ok(())
}
