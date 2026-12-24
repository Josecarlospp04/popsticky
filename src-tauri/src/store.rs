//! Datos en memoria con copia en un archivo JSON.

use std::{
    fs,
    io::{ErrorKind, Write},
    path::{Path, PathBuf},
    sync::{
        Mutex, MutexGuard, PoisonError,
        atomic::{AtomicBool, Ordering},
    },
};

use chrono::Local;

use crate::{
    error::Result,
    model::{AppData, Geometry},
};

pub struct Store {
    path: PathBuf,
    data: Mutex<AppData>,
    /// Hay cambios menores (posición de ventanas) sin escribir todavía.
    dirty: AtomicBool,
    warning: Option<String>,
}

impl Store {
    pub fn load(dir: &Path) -> Result<Self> {
        fs::create_dir_all(dir)?;
        let path = dir.join("popsticky.json");
        let mut warning = None;
        let data = match fs::read(&path) {
            Ok(bytes) => match serde_json::from_slice::<AppData>(&bytes) {
                Ok(mut data) => {
                    let from = data.version;
                    if data.migrate() {
                        // Copia tal cual del archivo anterior, por si hubiera que volver atrás.
                        fs::copy(&path, dir.join(format!("popsticky.v{from}.json")))?;
                        write_atomic(&path, &data)?;
                    }
                    data
                }
                Err(e) => {
                    // Nunca se pisa un archivo ilegible: se aparta para poder recuperarlo.
                    let stamp = Local::now().format("%Y%m%d-%H%M%S");
                    let backup = dir.join(format!("popsticky.dañado-{stamp}.json"));
                    fs::rename(&path, &backup)?;
                    eprintln!("datos ilegibles ({e}); copia en {}", backup.display());
                    warning = Some(format!(
                        "No se pudieron leer tus notas guardadas. El archivo original está en {}",
                        backup.display()
                    ));
                    AppData::default()
                }
            },
            Err(e) if e.kind() == ErrorKind::NotFound => AppData::default(),
            Err(e) => return Err(e.into()),
        };
        Ok(Self {
            path,
            data: Mutex::new(data),
            dirty: AtomicBool::new(false),
            warning,
        })
    }

    pub fn warning(&self) -> Option<String> {
        self.warning.clone()
    }

    fn lock(&self) -> MutexGuard<'_, AppData> {
        self.data.lock().unwrap_or_else(PoisonError::into_inner)
    }

    pub fn read<R>(&self, f: impl FnOnce(&AppData) -> R) -> R {
        f(&self.lock())
    }

    /// Aplica un cambio y lo guarda. Si algo falla, los datos en memoria quedan como estaban.
    pub fn mutate<R>(&self, f: impl FnOnce(&mut AppData) -> Result<R>) -> Result<R> {
        let mut guard = self.lock();
        let mut draft = guard.clone();
        let out = f(&mut draft)?;
        write_atomic(&self.path, &draft)?;
        *guard = draft;
        self.dirty.store(false, Ordering::Relaxed);
        Ok(out)
    }

    /// Mover una ventana genera muchos eventos: se anota en memoria y se guarda después.
    pub fn set_geometry(&self, id: &str, geometry: Geometry) {
        if let Ok(note) = self.lock().note_mut(id) {
            note.geometry = Some(geometry);
            self.dirty.store(true, Ordering::Relaxed);
        }
    }

    pub fn flush(&self) -> Result<()> {
        let guard = self.lock();
        if self.dirty.load(Ordering::Relaxed) {
            write_atomic(&self.path, &guard)?;
            self.dirty.store(false, Ordering::Relaxed);
        }
        Ok(())
    }
}

/// Escribe en un temporal y lo renombra: un corte de luz no deja el archivo a medias.
fn write_atomic(path: &Path, data: &AppData) -> Result<()> {
    let tmp = path.with_extension("json.tmp");
    let mut file = fs::File::create(&tmp)?;
    file.write_all(&serde_json::to_vec_pretty(data)?)?;
    file.sync_all()?;
    drop(file);
    fs::rename(&tmp, path)?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        error::AppError,
        model::{Note, Reminder, Rule},
    };

    fn note(id: &str) -> Note {
        let now = chrono::NaiveDate::from_ymd_opt(2026, 7, 1)
            .and_then(|d| d.and_hms_opt(9, 0, 0))
            .unwrap();
        let mut n = Note::new(id.into(), now);
        n.body = "línea 1\nlínea 2 ñ".into();
        n.reminders = vec![Reminder::new("r".into(), Rule::Once { at: now }, now)];
        n
    }

    #[test]
    fn guarda_y_vuelve_a_cargar_igual() {
        let dir = tempfile::tempdir().unwrap();
        let store = Store::load(dir.path()).unwrap();
        store
            .mutate(|d| {
                d.notes.push(note("a"));
                Ok(())
            })
            .unwrap();
        let again = Store::load(dir.path()).unwrap();
        assert_eq!(store.read(Clone::clone), again.read(Clone::clone));
        assert!(again.warning().is_none());
    }

    #[test]
    fn convierte_las_notas_de_la_version_0_1_sin_perder_nada() {
        let dir = tempfile::tempdir().unwrap();
        let old = r#"{"version":1,"notes":[
            {"id":"a","title":"T","body":"B","color":"pink","targetAt":"2026-07-10T15:00",
             "status":"active","pinned":true,"floating":true,
             "geometry":{"x":1,"y":2,"width":300,"height":200},
             "createdAt":"2026-07-01T09:00:00","updatedAt":"2026-07-01T09:00:00",
             "acknowledgedUntil":"2026-07-07T09:01:00","snoozedUntil":"2026-07-07T10:01:00"},
            {"id":"b","title":"","body":"sin fecha","color":"sky","targetAt":null,
             "status":"completed","pinned":false,"floating":false,"geometry":null,
             "createdAt":"2026-07-01T09:00:00","updatedAt":"2026-07-01T09:00:00",
             "acknowledgedUntil":"2026-07-01T09:00:00","snoozedUntil":null}],
            "settings":{"daysBefore":[5],"times":["10:30"],"sound":false}}"#;
        fs::write(dir.path().join("popsticky.json"), old).unwrap();
        let first = Store::load(dir.path()).unwrap().read(Clone::clone);
        let again = Store::load(dir.path()).unwrap().read(Clone::clone);
        assert_eq!(first, again);
        let (a, b) = (&first.notes[0], &first.notes[1]);
        let at = chrono::NaiveDate::from_ymd_opt(2026, 7, 10)
            .and_then(|d| d.and_hms_opt(15, 0, 0))
            .unwrap();
        let [reminder] = &a.reminders[..] else {
            panic!("debe quedar un recordatorio")
        };
        assert_eq!(reminder.rule, Rule::Once { at });
        assert_eq!(
            reminder.acknowledged_until.to_string(),
            "2026-07-07 09:01:00"
        );
        let snooze = reminder.snooze.unwrap();
        assert_eq!(
            (snooze.until.to_string().as_str(), snooze.target),
            ("2026-07-07 10:01:00", at)
        );
        assert!(a.pinned && a.floating && a.geometry.is_some());
        assert!(b.reminders.is_empty());
        assert_eq!(first.settings.days_before, [5]);
        let copy = fs::read_to_string(dir.path().join("popsticky.v1.json")).unwrap();
        assert_eq!(copy, old);
    }

    #[test]
    fn un_archivo_danado_se_aparta_sin_perderlo() {
        let dir = tempfile::tempdir().unwrap();
        fs::write(dir.path().join("popsticky.json"), "{ roto").unwrap();
        let store = Store::load(dir.path()).unwrap();
        assert!(store.warning().is_some());
        let saved = fs::read_dir(dir.path())
            .unwrap()
            .filter_map(|e| fs::read_to_string(e.unwrap().path()).ok())
            .any(|s| s == "{ roto");
        assert!(saved);
    }

    #[test]
    fn un_cambio_fallido_no_altera_los_datos() {
        let dir = tempfile::tempdir().unwrap();
        let store = Store::load(dir.path()).unwrap();
        let r: Result<()> = store.mutate(|d| {
            d.notes.push(note("a"));
            Err(AppError::NoteNotFound)
        });
        assert!(r.is_err());
        assert_eq!(store.read(|d| d.notes.len()), 0);
    }

    #[test]
    fn la_posicion_se_escribe_al_vaciar() {
        let dir = tempfile::tempdir().unwrap();
        let store = Store::load(dir.path()).unwrap();
        store
            .mutate(|d| {
                d.notes.push(note("a"));
                Ok(())
            })
            .unwrap();
        let g = Geometry {
            x: -5,
            y: 7,
            width: 300,
            height: 200,
        };
        store.set_geometry("a", g);
        store.flush().unwrap();
        let again = Store::load(dir.path()).unwrap();
        assert_eq!(again.read(|d| d.notes[0].geometry), Some(g));
    }
}
