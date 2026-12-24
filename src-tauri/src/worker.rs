//! Revisión periódica de recordatorios.

use std::{
    sync::{Mutex, PoisonError},
    time::Duration,
};

use chrono::Local;
use tauri::{AppHandle, Manager};
use tokio::time::MissedTickBehavior;

use crate::{error::Result, model::Note, reminders, store::Store, windows};

const TICK: Duration = Duration::from_secs(30);

/// Evita que dos revisiones simultáneas abran dos alertas.
#[derive(Default)]
pub struct AlertGate(Mutex<()>);

pub fn spawn(app: AppHandle) {
    // El runtime de Tauri es Tokio.
    tauri::async_runtime::spawn(async move {
        let mut ticker = tokio::time::interval(TICK);
        ticker.set_missed_tick_behavior(MissedTickBehavior::Delay);
        loop {
            ticker.tick().await;
            check_and_log(&app);
        }
    });
}

/// Tras cerrar una alerta, muestra la siguiente pendiente sin esperar al próximo ciclo.
pub fn check_soon(app: AppHandle) {
    tauri::async_runtime::spawn(async move {
        tokio::time::sleep(Duration::from_millis(400)).await;
        check_and_log(&app);
    });
}

fn check_and_log(app: &AppHandle) {
    if let Err(e) = check(app) {
        eprintln!("fallo al revisar recordatorios: {e}");
    }
}

fn check(app: &AppHandle) -> Result<()> {
    let gate = app.state::<AlertGate>();
    let _gate = gate.0.lock().unwrap_or_else(PoisonError::into_inner);
    let store = app.state::<Store>();
    let now = Local::now().naive_local();

    if let Err(e) = store.flush() {
        // No debe impedir que salga un aviso.
        eprintln!("no se pudieron guardar las posiciones: {e}");
    }

    if let Some(alert) = windows::alert_window(app) {
        // La nota pudo borrarse o completarse justo mientras se creaba su alerta. Como no se puede
        // cerrar a mano, quedaría bloqueando las demás. Al destruirse se vuelve a revisar.
        let wanted = alert
            .label()
            .strip_prefix(windows::ALERT_PREFIX)
            .is_some_and(|id| store.read(|d| d.note(id).is_ok_and(Note::can_remind)));
        if !wanted {
            alert.destroy()?;
            return Ok(());
        }
        // Sigue sin respuesta. Si la ocultaron (Cmd+H, Mostrar escritorio), vuelve a salir.
        if !alert.is_visible()? || alert.is_minimized()? {
            alert.unminimize()?;
            alert.show()?;
        }
        return Ok(());
    }

    let jumped = store.read(|d| {
        d.notes
            .iter()
            .any(|n| reminders::heal_clock_jump(&mut n.clone(), now))
    });
    if jumped {
        store.mutate(|d| {
            for note in &mut d.notes {
                reminders::heal_clock_jump(note, now);
            }
            Ok(())
        })?;
    }

    let next = store.read(|d| {
        d.notes
            .iter()
            .filter_map(|n| reminders::due(n, &d.settings, now).map(|due| (due.at, n)))
            .min_by_key(|(at, _)| *at)
            .map(|(_, n)| n.clone())
    });
    match next {
        Some(note) => windows::open_alert(app, &note),
        None => Ok(()),
    }
}
