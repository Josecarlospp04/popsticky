//! Comandos que usa el frontend. Todos son `async` porque pueden abrir o cerrar ventanas.

use chrono::{Duration, Local, NaiveDateTime, SubsecRound};
use serde::Serialize;
use tauri::{AppHandle, Emitter, Manager, State};
use tauri_plugin_autostart::ManagerExt;

use crate::{
    error::{AppError, Result},
    model::{Due, Note, NotePatch, Settings},
    reminders,
    store::Store,
    windows,
};

const NOTES_CHANGED: &str = "notes-changed";
const SETTINGS_CHANGED: &str = "settings-changed";

fn now() -> NaiveDateTime {
    Local::now().naive_local().trunc_subsecs(0)
}

/// Nota tal como la ve la interfaz, con sus fechas ya calculadas.
#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct NoteView {
    #[serde(flatten)]
    note: Note,
    next_reminder_at: Option<NaiveDateTime>,
    /// La próxima fecha o, si todas pasaron, la última.
    next_target_at: Option<NaiveDateTime>,
    /// Aviso sin responder: es lo que muestra la alerta.
    due: Option<Due>,
}

impl NoteView {
    fn new(note: &Note, settings: &Settings) -> Self {
        Self {
            note: note.clone(),
            next_reminder_at: reminders::next(note, settings, now()),
            next_target_at: reminders::next_target(note, now()),
            due: reminders::due(note, settings, now()),
        }
    }
}

fn notify(app: &AppHandle, event: &str) {
    if let Err(e) = app.emit(event, ()) {
        eprintln!("no se pudo emitir {event}: {e}");
    }
}

#[tauri::command]
pub async fn get_notes(store: State<'_, Store>) -> Result<Vec<NoteView>> {
    Ok(store.read(|d| {
        d.notes
            .iter()
            .map(|n| NoteView::new(n, &d.settings))
            .collect()
    }))
}

#[tauri::command]
pub async fn get_note(store: State<'_, Store>, id: String) -> Result<NoteView> {
    store.read(|d| d.note(&id).map(|n| NoteView::new(n, &d.settings)))
}

#[tauri::command]
pub async fn create_note(app: AppHandle, patch: NotePatch) -> Result<NoteView> {
    create(&app, patch)
}

fn create(app: &AppHandle, patch: NotePatch) -> Result<NoteView> {
    let view = app.state::<Store>().mutate(|d| {
        let mut note = Note::new(uuid::Uuid::new_v4().to_string(), now());
        note.apply(patch, now())?;
        d.notes.push(note.clone());
        Ok(NoteView::new(&note, &d.settings))
    })?;
    notify(app, NOTES_CHANGED);
    Ok(view)
}

/// Crea una nota vacía y la abre flotando. La usa la bandeja del sistema.
pub fn quick_note(app: &AppHandle) -> Result<()> {
    let view = create(app, NotePatch::default())?;
    set_floating(app, &view.note.id)
}

#[tauri::command]
pub async fn update_note(app: AppHandle, id: String, patch: NotePatch) -> Result<NoteView> {
    let view = app.state::<Store>().mutate(|d| {
        let settings = d.settings.clone();
        let note = d.note_mut(&id)?;
        note.apply(patch, now())?;
        Ok(NoteView::new(note, &settings))
    })?;
    // Se completó, o se quitó la fecha de la que avisaba: la alerta abierta ya no aplica.
    if view.due.is_none() {
        windows::destroy(&app, &windows::alert_label(&id))?;
    }
    if let Some(window) = app.get_webview_window(&windows::float_label(&id)) {
        window.set_always_on_top(view.note.pinned)?;
    }
    notify(&app, NOTES_CHANGED);
    Ok(view)
}

#[tauri::command]
pub async fn delete_note(app: AppHandle, id: String) -> Result<()> {
    app.state::<Store>().mutate(|d| {
        d.notes.retain(|n| n.id != id);
        Ok(())
    })?;
    windows::destroy(&app, &windows::alert_label(&id))?;
    windows::destroy(&app, &windows::float_label(&id))?;
    notify(&app, NOTES_CHANGED);
    Ok(())
}

/// Descarta una nota que se abrió y quedó vacía.
#[tauri::command]
pub async fn discard_if_blank(app: AppHandle, id: String) -> Result<()> {
    let blank = app
        .state::<Store>()
        .read(|d| d.note(&id).is_ok_and(|n| n.is_blank() && !n.floating));
    if blank {
        delete_note(app, id).await?;
    }
    Ok(())
}

#[tauri::command]
pub async fn open_float_note(app: AppHandle, id: String) -> Result<()> {
    set_floating(&app, &id)
}

fn set_floating(app: &AppHandle, id: &str) -> Result<()> {
    let note = app.state::<Store>().mutate(|d| {
        let note = d.note_mut(id)?;
        note.floating = true;
        Ok(note.clone())
    })?;
    windows::open_float(app, &note, true)?;
    notify(app, NOTES_CHANGED);
    Ok(())
}

#[tauri::command]
pub async fn close_float_note(app: AppHandle, id: String) -> Result<()> {
    app.state::<Store>().mutate(|d| {
        d.note_mut(&id)?.floating = false;
        Ok(())
    })?;
    windows::destroy(&app, &windows::float_label(&id))?;
    notify(&app, NOTES_CHANGED);
    discard_if_blank(app, id).await
}

#[tauri::command]
pub async fn get_settings(app: AppHandle, store: State<'_, Store>) -> Result<Settings> {
    let mut settings = store.read(|d| d.settings.clone());
    // El usuario pudo cambiarlo desde el Administrador de tareas: manda el sistema.
    if let Ok(enabled) = app.autolaunch().is_enabled() {
        settings.autostart = enabled;
    }
    Ok(settings)
}

#[tauri::command]
pub async fn save_settings(app: AppHandle, settings: Settings) -> Result<Settings> {
    let settings = settings.validated()?;
    let launcher = app.autolaunch();
    if launcher.is_enabled().unwrap_or(false) != settings.autostart {
        let change = if settings.autostart {
            launcher.enable()
        } else {
            launcher.disable()
        };
        change.map_err(|e| AppError::Autostart(e.to_string()))?;
    }
    let now = now();
    let saved = app.state::<Store>().mutate(|d| {
        let old = std::mem::replace(&mut d.settings, settings);
        for note in &mut d.notes {
            reminders::settings_changed(note, &old, now);
        }
        Ok(d.settings.clone())
    })?;
    notify(&app, SETTINGS_CHANGED);
    notify(&app, NOTES_CHANGED);
    Ok(saved)
}

/// "Entendido": marca este aviso como visto.
#[tauri::command]
pub async fn dismiss_reminder(app: AppHandle, id: String, reminder_id: String) -> Result<()> {
    resolve_reminder(&app, &id, &reminder_id, None)
}

#[tauri::command]
pub async fn snooze_reminder(
    app: AppHandle,
    id: String,
    reminder_id: String,
    minutes: u32,
) -> Result<()> {
    if !(1..=24 * 60).contains(&minutes) {
        return Err(AppError::Invalid(
            "El plazo para posponer no es válido".into(),
        ));
    }
    resolve_reminder(
        &app,
        &id,
        &reminder_id,
        Some(Duration::minutes(i64::from(minutes))),
    )
}

fn resolve_reminder(
    app: &AppHandle,
    id: &str,
    reminder_id: &str,
    snooze: Option<Duration>,
) -> Result<()> {
    app.state::<Store>().mutate(|d| {
        let settings = d.settings.clone();
        reminders::answer(d.note_mut(id)?, reminder_id, &settings, snooze, now());
        Ok(())
    })?;
    windows::destroy(app, &windows::alert_label(id))?;
    notify(app, NOTES_CHANGED);
    Ok(())
}

#[tauri::command]
pub async fn get_startup_warning(store: State<'_, Store>) -> Result<Option<String>> {
    Ok(store.warning())
}
