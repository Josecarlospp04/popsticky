//! Modelos de datos. Las fechas son hora local sin zona: lo que marca el reloj del equipo.

use chrono::{Datelike, NaiveDateTime, NaiveTime};
use serde::{Deserialize, Deserializer, Serialize};

use crate::error::{AppError, Result};

/// 2: `reminders` reemplaza a la fecha única `targetAt`.
pub const DATA_VERSION: u32 = 2;
pub const MAX_DAYS_BEFORE: u32 = 365;
pub const MAX_TIMES_PER_DAY: usize = 12;

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum NoteColor {
    #[default]
    Yellow,
    Mint,
    Sky,
    Pink,
    Lavender,
    Graphite,
}

impl NoteColor {
    /// Fondo de la nota. Debe coincidir con `src/index.css`.
    pub fn rgb(self) -> (u8, u8, u8) {
        match self {
            Self::Yellow => (0xFF, 0xF1, 0xA3),
            Self::Mint => (0xCB, 0xF1, 0xDA),
            Self::Sky => (0xCD, 0xE8, 0xFB),
            Self::Pink => (0xFF, 0xD7, 0xE2),
            Self::Lavender => (0xE2, 0xDA, 0xFB),
            Self::Graphite => (0x3F, 0x44, 0x4D),
        }
    }
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum NoteStatus {
    #[default]
    Active,
    Completed,
}

/// Posición y tamaño de una nota flotante, en píxeles físicos.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct Geometry {
    pub x: i32,
    pub y: i32,
    pub width: u32,
    pub height: u32,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Note {
    pub id: String,
    #[serde(default)]
    pub title: String,
    #[serde(default)]
    pub body: String,
    #[serde(default)]
    pub color: NoteColor,
    #[serde(default)]
    pub reminders: Vec<Reminder>,
    #[serde(default)]
    pub status: NoteStatus,
    #[serde(default)]
    pub pinned: bool,
    #[serde(default)]
    pub floating: bool,
    #[serde(default)]
    pub geometry: Option<Geometry>,
    pub created_at: NaiveDateTime,
    pub updated_at: NaiveDateTime,
    #[serde(flatten, skip_serializing)]
    legacy: LegacyDate,
}

/// Fecha única de la versión 0.1. Solo se lee, para convertirla en un recordatorio.
#[derive(Debug, Clone, Default, PartialEq, Deserialize)]
#[serde(rename_all = "camelCase", default)]
struct LegacyDate {
    #[serde(deserialize_with = "minute_opt")]
    target_at: Option<NaiveDateTime>,
    acknowledged_until: Option<NaiveDateTime>,
    snoozed_until: Option<NaiveDateTime>,
}

impl Note {
    pub fn new(id: String, now: NaiveDateTime) -> Self {
        Self {
            id,
            title: String::new(),
            body: String::new(),
            color: NoteColor::default(),
            reminders: Vec::new(),
            status: NoteStatus::Active,
            pinned: false,
            floating: false,
            geometry: None,
            created_at: now,
            updated_at: now,
            legacy: LegacyDate::default(),
        }
    }

    pub fn is_blank(&self) -> bool {
        self.title.trim().is_empty() && self.body.trim().is_empty() && self.reminders.is_empty()
    }

    pub fn can_remind(&self) -> bool {
        self.status == NoteStatus::Active && !self.reminders.is_empty()
    }

    /// Aplica los cambios. Un recordatorio que no cambió conserva lo visto y lo pospuesto;
    /// uno nuevo o editado empieza ahora, así que no dispara horas ya pasadas.
    pub fn apply(&mut self, patch: NotePatch, now: NaiveDateTime) -> Result<()> {
        if let Some(inputs) = patch.reminders {
            let mut reminders: Vec<Reminder> = Vec::with_capacity(inputs.len());
            for ReminderInput { id, rule } in inputs {
                let rule = rule.validated()?;
                if id.is_empty() || reminders.iter().any(|r| r.id == id) {
                    return Err(invalid_reminder());
                }
                let same = |r: &&Reminder| r.id == id && r.rule == rule;
                reminders.push(match self.reminders.iter().find(same) {
                    Some(old) => old.clone(),
                    None => Reminder::new(id, rule, now),
                });
            }
            self.reminders = reminders;
        }
        if let Some(status) = patch.status
            && status != self.status
        {
            self.status = status;
            for reminder in &mut self.reminders {
                reminder.acknowledge(now);
            }
        }
        if let Some(v) = patch.title {
            self.title = v;
        }
        if let Some(v) = patch.body {
            self.body = v;
        }
        if let Some(v) = patch.color {
            self.color = v;
        }
        if let Some(v) = patch.pinned {
            self.pinned = v;
        }
        self.updated_at = now;
        Ok(())
    }
}

fn invalid_reminder() -> AppError {
    AppError::Invalid("El recordatorio no es válido".into())
}

/// Un recordatorio y su propio registro de avisos: responder a uno no afecta a los demás.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Reminder {
    pub id: String,
    #[serde(flatten)]
    pub rule: Rule,
    /// Todos los avisos hasta este momento ya se vieron y confirmaron.
    pub acknowledged_until: NaiveDateTime,
    #[serde(default)]
    pub snooze: Option<Snooze>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct Snooze {
    pub until: NaiveDateTime,
    /// Fecha de la que avisaba, para volver a mostrarlo igual.
    pub target: NaiveDateTime,
}

impl Reminder {
    pub fn new(id: String, rule: Rule, now: NaiveDateTime) -> Self {
        Self {
            id,
            rule,
            acknowledged_until: now,
            snooze: None,
        }
    }

    pub fn acknowledge(&mut self, now: NaiveDateTime) {
        self.acknowledged_until = now;
        self.snooze = None;
    }
}

/// Lo que envía la interfaz: el registro de avisos lo lleva solo el backend.
#[derive(Debug, Deserialize)]
pub struct ReminderInput {
    pub id: String,
    #[serde(flatten)]
    pub rule: Rule,
}

/// Cuándo avisa un recordatorio.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "lowercase")]
pub enum Rule {
    /// Fecha concreta. Se le aplican los días de anticipación de la configuración.
    Once {
        #[serde(with = "minute")]
        at: NaiveDateTime,
    },
    /// Días de la semana, de 1 (lunes) a 7 (domingo). Avisa solo a su hora.
    Weekly {
        weekdays: Vec<u8>,
        #[serde(with = "hhmm")]
        time: NaiveTime,
    },
    /// Día del mes. Si el mes es más corto, el último día. Avisa solo a su hora.
    Monthly {
        day: u32,
        #[serde(with = "hhmm")]
        time: NaiveTime,
    },
}

impl Rule {
    fn validated(mut self) -> Result<Self> {
        let valid = match &mut self {
            Self::Once { at } => (2000..=9999).contains(&at.year()),
            Self::Weekly { weekdays, .. } => {
                weekdays.sort_unstable();
                weekdays.dedup();
                !weekdays.is_empty() && weekdays.iter().all(|d| (1..=7).contains(d))
            }
            Self::Monthly { day, .. } => (1..=31).contains(day),
        };
        if valid {
            Ok(self)
        } else {
            Err(invalid_reminder())
        }
    }
}

/// Aviso que toca mostrar.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Due {
    /// Momento en que debía salir.
    pub at: NaiveDateTime,
    /// Fecha de la que avisa: con anticipación, es posterior a `at`.
    pub target: NaiveDateTime,
    pub reminder: Reminder,
}

/// Cambios parciales: un campo ausente no se toca. `reminders` reemplaza la lista completa.
#[derive(Debug, Default, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct NotePatch {
    pub title: Option<String>,
    pub body: Option<String>,
    pub color: Option<NoteColor>,
    pub reminders: Option<Vec<ReminderInput>>,
    pub status: Option<NoteStatus>,
    pub pinned: Option<bool>,
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum ScheduleMode {
    #[default]
    Fixed,
    Interval,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct Settings {
    /// Días de anticipación. 0 es el mismo día.
    pub days_before: Vec<u32>,
    pub schedule_mode: ScheduleMode,
    /// Horas del día en modo `Fixed`.
    #[serde(with = "hhmm_vec")]
    pub times: Vec<NaiveTime>,
    /// Modo `Interval`: cada cuántas horas, dentro de la franja.
    pub interval_hours: u32,
    #[serde(with = "hhmm")]
    pub window_start: NaiveTime,
    #[serde(with = "hhmm")]
    pub window_end: NaiveTime,
    /// Avisar además a la hora exacta de la nota.
    pub notify_at_target: bool,
    pub sound: bool,
    pub snooze_enabled: bool,
    pub autostart: bool,
}

fn hm(h: u32, m: u32) -> NaiveTime {
    NaiveTime::from_hms_opt(h, m, 0).unwrap_or_default()
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            days_before: vec![3, 1, 0],
            schedule_mode: ScheduleMode::Fixed,
            times: vec![hm(9, 0), hm(16, 0)],
            interval_hours: 3,
            window_start: hm(9, 0),
            window_end: hm(18, 0),
            notify_at_target: true,
            sound: true,
            snooze_enabled: true,
            autostart: false,
        }
    }
}

impl Settings {
    /// Ordena, quita duplicados y rechaza reglas imposibles.
    pub fn validated(mut self) -> Result<Self> {
        let invalid = |m: &str| Err(AppError::Invalid(m.into()));
        self.days_before.sort_unstable_by(|a, b| b.cmp(a));
        self.days_before.dedup();
        self.times.sort_unstable();
        self.times.dedup();
        if self.days_before.iter().any(|d| *d > MAX_DAYS_BEFORE) {
            return invalid("Los días de anticipación no pueden pasar de 365");
        }
        if self.times.is_empty() || self.times.len() > MAX_TIMES_PER_DAY {
            return invalid("Elige entre 1 y 12 horas de aviso al día");
        }
        if !(1..=12).contains(&self.interval_hours) {
            return invalid("El intervalo debe estar entre 1 y 12 horas");
        }
        if self.window_start > self.window_end {
            return invalid("La franja debe terminar después de empezar");
        }
        Ok(self)
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct AppData {
    pub version: u32,
    pub notes: Vec<Note>,
    pub settings: Settings,
}

impl Default for AppData {
    fn default() -> Self {
        Self {
            version: DATA_VERSION,
            notes: Vec::new(),
            settings: Settings::default(),
        }
    }
}

impl AppData {
    /// Convierte datos de versiones anteriores. Devuelve `true` si cambió algo.
    pub fn migrate(&mut self) -> bool {
        if self.version >= DATA_VERSION {
            return false;
        }
        for note in &mut self.notes {
            let legacy = std::mem::take(&mut note.legacy);
            if let Some(at) = legacy.target_at {
                let seen = legacy.acknowledged_until.unwrap_or(note.updated_at);
                let mut reminder = Reminder::new("1".into(), Rule::Once { at }, seen);
                reminder.snooze = legacy
                    .snoozed_until
                    .map(|until| Snooze { until, target: at });
                note.reminders.push(reminder);
            }
        }
        self.version = DATA_VERSION;
        true
    }

    pub fn note(&self, id: &str) -> Result<&Note> {
        self.notes
            .iter()
            .find(|n| n.id == id)
            .ok_or(AppError::NoteNotFound)
    }

    pub fn note_mut(&mut self, id: &str) -> Result<&mut Note> {
        self.notes
            .iter_mut()
            .find(|n| n.id == id)
            .ok_or(AppError::NoteNotFound)
    }
}

// Formatos de los campos `datetime-local` y `time` de HTML.
const MINUTE: &str = "%Y-%m-%dT%H:%M";
const HHMM: &str = "%H:%M";

mod minute {
    use super::{Deserialize, MINUTE, NaiveDateTime};
    use serde::{Deserializer, Serializer, de::Error};

    pub fn serialize<S: Serializer>(v: &NaiveDateTime, s: S) -> Result<S::Ok, S::Error> {
        s.collect_str(&v.format(MINUTE))
    }

    pub fn deserialize<'de, D: Deserializer<'de>>(d: D) -> Result<NaiveDateTime, D::Error> {
        let s = String::deserialize(d)?;
        NaiveDateTime::parse_from_str(&s, MINUTE).map_err(D::Error::custom)
    }
}

fn minute_opt<'de, D: Deserializer<'de>>(
    d: D,
) -> std::result::Result<Option<NaiveDateTime>, D::Error> {
    #[derive(Deserialize)]
    struct Minute(#[serde(with = "minute")] NaiveDateTime);
    Ok(Option::<Minute>::deserialize(d)?.map(|m| m.0))
}

mod hhmm {
    use super::{Deserialize, HHMM, NaiveTime};
    use serde::{Deserializer, Serializer, de::Error};

    pub fn serialize<S: Serializer>(v: &NaiveTime, s: S) -> Result<S::Ok, S::Error> {
        s.collect_str(&v.format(HHMM))
    }

    pub fn deserialize<'de, D: Deserializer<'de>>(d: D) -> Result<NaiveTime, D::Error> {
        let s = String::deserialize(d)?;
        NaiveTime::parse_from_str(&s, HHMM).map_err(D::Error::custom)
    }
}

mod hhmm_vec {
    use super::{Deserialize, HHMM, NaiveTime};
    use serde::{Deserializer, Serializer, de::Error};

    pub fn serialize<S: Serializer>(v: &[NaiveTime], s: S) -> Result<S::Ok, S::Error> {
        s.collect_seq(v.iter().map(|t| t.format(HHMM).to_string()))
    }

    pub fn deserialize<'de, D: Deserializer<'de>>(d: D) -> Result<Vec<NaiveTime>, D::Error> {
        Vec::<String>::deserialize(d)?
            .iter()
            .map(|s| NaiveTime::parse_from_str(s, HHMM).map_err(D::Error::custom))
            .collect()
    }
}
