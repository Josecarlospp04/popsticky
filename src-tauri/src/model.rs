//! Modelos de datos. Las fechas son hora local sin zona: lo que marca el reloj del equipo.

use chrono::{Datelike, NaiveDateTime, NaiveTime};
use serde::{Deserialize, Deserializer, Serialize};

use crate::error::{AppError, Result};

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
    #[serde(default, with = "minute_opt")]
    pub target_at: Option<NaiveDateTime>,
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
    /// Todos los avisos hasta este momento ya se vieron y confirmaron.
    pub acknowledged_until: NaiveDateTime,
    #[serde(default)]
    pub snoozed_until: Option<NaiveDateTime>,
}

impl Note {
    pub fn new(id: String, now: NaiveDateTime) -> Self {
        Self {
            id,
            title: String::new(),
            body: String::new(),
            color: NoteColor::default(),
            target_at: None,
            status: NoteStatus::Active,
            pinned: false,
            floating: false,
            geometry: None,
            created_at: now,
            updated_at: now,
            acknowledged_until: now,
            snoozed_until: None,
        }
    }

    pub fn is_blank(&self) -> bool {
        self.title.trim().is_empty() && self.body.trim().is_empty() && self.target_at.is_none()
    }

    pub fn can_remind(&self) -> bool {
        self.status == NoteStatus::Active && self.target_at.is_some()
    }

    pub fn acknowledge(&mut self, now: NaiveDateTime) {
        self.acknowledged_until = now;
        self.snoozed_until = None;
    }

    /// Aplica los cambios. Si cambia cuándo o si debe avisar, el registro de avisos empieza de nuevo.
    pub fn apply(&mut self, patch: NotePatch, now: NaiveDateTime) -> Result<()> {
        if let Some(Some(target)) = patch.target_at
            && !(2000..=9999).contains(&target.year())
        {
            return Err(AppError::Invalid("La fecha no es válida".into()));
        }
        let before = (self.target_at, self.status);
        if let Some(v) = patch.title {
            self.title = v;
        }
        if let Some(v) = patch.body {
            self.body = v;
        }
        if let Some(v) = patch.color {
            self.color = v;
        }
        if let Some(v) = patch.target_at {
            self.target_at = v;
        }
        if let Some(v) = patch.status {
            self.status = v;
        }
        if let Some(v) = patch.pinned {
            self.pinned = v;
        }
        if before != (self.target_at, self.status) {
            self.acknowledge(now);
        }
        self.updated_at = now;
        Ok(())
    }
}

/// Cambios parciales: un campo ausente no se toca. `targetAt: null` quita la fecha.
#[derive(Debug, Default, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct NotePatch {
    pub title: Option<String>,
    pub body: Option<String>,
    pub color: Option<NoteColor>,
    #[serde(deserialize_with = "present_minute_opt")]
    pub target_at: Option<Option<NaiveDateTime>>,
    pub status: Option<NoteStatus>,
    pub pinned: Option<bool>,
}

fn present_minute_opt<'de, D: Deserializer<'de>>(
    d: D,
) -> std::result::Result<Option<Option<NaiveDateTime>>, D::Error> {
    minute_opt::deserialize(d).map(Some)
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
            version: 1,
            notes: Vec::new(),
            settings: Settings::default(),
        }
    }
}

impl AppData {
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

mod minute_opt {
    use super::{Deserialize, MINUTE, NaiveDateTime};
    use serde::{Deserializer, Serializer, de::Error};

    pub fn serialize<S: Serializer>(v: &Option<NaiveDateTime>, s: S) -> Result<S::Ok, S::Error> {
        match v {
            Some(v) => s.collect_str(&v.format(MINUTE)),
            None => s.serialize_none(),
        }
    }

    pub fn deserialize<'de, D: Deserializer<'de>>(d: D) -> Result<Option<NaiveDateTime>, D::Error> {
        Option::<String>::deserialize(d)?
            .map(|s| NaiveDateTime::parse_from_str(&s, MINUTE).map_err(D::Error::custom))
            .transpose()
    }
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
