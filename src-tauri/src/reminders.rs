//! Motor de recordatorios. Funciones puras: reciben la hora, no la consultan.

use std::collections::BTreeSet;

use chrono::{Duration, NaiveDateTime, NaiveTime};

use crate::model::{Note, NoteStatus, ScheduleMode, Settings};

/// Horas del día en las que toca avisar.
pub fn daily_times(settings: &Settings) -> Vec<NaiveTime> {
    match settings.schedule_mode {
        ScheduleMode::Fixed => settings.times.clone(),
        ScheduleMode::Interval => {
            let step = Duration::hours(i64::from(settings.interval_hours.max(1)));
            let mut times = Vec::new();
            let mut t = settings.window_start;
            while t <= settings.window_end {
                times.push(t);
                // `wrapped` distinto de cero significa que se pasó de medianoche.
                let (next, wrapped) = t.overflowing_add_signed(step);
                if wrapped != 0 {
                    break;
                }
                t = next;
            }
            times
        }
    }
}

/// Todos los avisos que las reglas generan para una fecha objetivo.
pub fn occurrences(target: NaiveDateTime, settings: &Settings) -> BTreeSet<NaiveDateTime> {
    let times = daily_times(settings);
    let mut all: BTreeSet<_> = settings
        .days_before
        .iter()
        .filter_map(|d| {
            target
                .date()
                .checked_sub_signed(Duration::days(i64::from(*d)))
        })
        .flat_map(|date| times.iter().map(move |t| date.and_time(*t)))
        .collect();
    if settings.notify_at_target {
        all.insert(target);
    }
    all
}

fn active_target(note: &Note) -> Option<NaiveDateTime> {
    note.target_at.filter(|_| note.status == NoteStatus::Active)
}

/// Aviso pendiente de mostrar, si lo hay. Varios avisos perdidos cuentan como uno.
pub fn due(note: &Note, settings: &Settings, now: NaiveDateTime) -> Option<NaiveDateTime> {
    let target = active_target(note)?;
    if let Some(at) = note.snoozed_until.filter(|at| *at <= now) {
        return Some(at);
    }
    occurrences(target, settings)
        .into_iter()
        .rfind(|at| *at > note.acknowledged_until && *at <= now)
}

/// Próximo aviso futuro, para mostrarlo en la interfaz.
pub fn next(note: &Note, settings: &Settings, now: NaiveDateTime) -> Option<NaiveDateTime> {
    let target = active_target(note)?;
    occurrences(target, settings)
        .into_iter()
        .chain(note.snoozed_until)
        .filter(|at| *at > now)
        .min()
}

/// Si el reloj del equipo estuvo adelantado y se corrigió, la marca de avisos vistos
/// quedaría en el futuro y silenciaría la nota. Devuelve `true` si hubo que corregirla.
/// El margen evita reaccionar al cambio de horario.
pub fn heal_clock_jump(note: &mut Note, now: NaiveDateTime) -> bool {
    if note.acknowledged_until <= now + Duration::hours(2) {
        return false;
    }
    note.acknowledged_until = now;
    true
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::NotePatch;

    fn at(s: &str) -> NaiveDateTime {
        NaiveDateTime::parse_from_str(s, "%Y-%m-%d %H:%M").unwrap()
    }

    fn time(s: &str) -> NaiveTime {
        NaiveTime::parse_from_str(s, "%H:%M").unwrap()
    }

    /// Nota para el viernes 10 a las 15:00, creada el día 1. Reglas: 3, 1 y 0 días, 09:00 y 16:00.
    fn note() -> Note {
        let mut n = Note::new("n".into(), at("2026-07-01 12:00"));
        n.target_at = Some(at("2026-07-10 15:00"));
        n
    }

    #[test]
    fn genera_un_aviso_por_dia_y_hora_mas_la_hora_exacta() {
        let all: Vec<_> = occurrences(at("2026-07-10 15:00"), &Settings::default())
            .into_iter()
            .collect();
        assert_eq!(
            all,
            [
                "2026-07-07 09:00",
                "2026-07-07 16:00",
                "2026-07-09 09:00",
                "2026-07-09 16:00",
                "2026-07-10 09:00",
                "2026-07-10 15:00",
                "2026-07-10 16:00",
            ]
            .map(at)
        );
    }

    #[test]
    fn dispara_en_su_minuto_y_no_antes() {
        let s = Settings::default();
        assert_eq!(due(&note(), &s, at("2026-07-07 08:59")), None);
        assert_eq!(
            due(&note(), &s, at("2026-07-07 09:00")),
            Some(at("2026-07-07 09:00"))
        );
    }

    #[test]
    fn no_repite_un_aviso_confirmado_y_si_el_siguiente() {
        let s = Settings::default();
        let mut n = note();
        n.acknowledge(at("2026-07-07 09:00"));
        assert_eq!(due(&n, &s, at("2026-07-07 09:00")), None);
        assert_eq!(due(&n, &s, at("2026-07-07 15:59")), None);
        assert_eq!(
            due(&n, &s, at("2026-07-07 16:00")),
            Some(at("2026-07-07 16:00"))
        );
    }

    #[test]
    fn sigue_pendiente_hasta_que_se_confirma() {
        let s = Settings::default();
        assert!(due(&note(), &s, at("2026-07-07 09:00")).is_some());
        assert!(due(&note(), &s, at("2026-07-08 11:00")).is_some());
    }

    #[test]
    fn varios_avisos_perdidos_se_juntan_en_uno() {
        let s = Settings::default();
        let mut n = note();
        let now = at("2026-07-09 17:00");
        assert_eq!(due(&n, &s, now), Some(at("2026-07-09 16:00")));
        n.acknowledge(now);
        assert_eq!(due(&n, &s, now), None);
    }

    #[test]
    fn posponer_vuelve_a_avisar_al_cumplirse_el_plazo() {
        let s = Settings::default();
        let mut n = note();
        n.acknowledge(at("2026-07-07 09:01"));
        n.snoozed_until = Some(at("2026-07-07 09:16"));
        assert_eq!(due(&n, &s, at("2026-07-07 09:15")), None);
        assert_eq!(
            next(&n, &s, at("2026-07-07 09:15")),
            Some(at("2026-07-07 09:16"))
        );
        assert!(due(&n, &s, at("2026-07-07 09:16")).is_some());
        n.acknowledge(at("2026-07-07 09:17"));
        assert_eq!(due(&n, &s, at("2026-07-07 09:30")), None);
    }

    #[test]
    fn completadas_y_sin_fecha_no_avisan() {
        let s = Settings::default();
        let now = at("2026-07-10 15:00");
        let mut n = note();
        n.status = NoteStatus::Completed;
        assert_eq!(due(&n, &s, now), None);
        assert_eq!(next(&n, &s, at("2026-07-02 00:00")), None);
        let mut n = note();
        n.target_at = None;
        assert_eq!(due(&n, &s, now), None);
    }

    #[test]
    fn una_nota_nueva_no_dispara_avisos_ya_pasados() {
        let s = Settings::default();
        let mut n = Note::new("n".into(), at("2026-07-10 10:00"));
        n.target_at = Some(at("2026-07-10 15:00"));
        assert_eq!(due(&n, &s, at("2026-07-10 10:01")), None);
        assert_eq!(
            next(&n, &s, at("2026-07-10 10:01")),
            Some(at("2026-07-10 15:00"))
        );
    }

    #[test]
    fn cambiar_la_fecha_reinicia_avisos_pero_editar_el_texto_no() {
        let mut n = note();
        n.snoozed_until = Some(at("2026-07-07 09:16"));
        let now = at("2026-07-07 09:05");
        n.apply(
            NotePatch {
                body: Some("hola".into()),
                ..Default::default()
            },
            now,
        )
        .unwrap();
        assert!(n.snoozed_until.is_some());
        n.apply(
            NotePatch {
                target_at: Some(Some(at("2026-08-01 10:00"))),
                ..Default::default()
            },
            now,
        )
        .unwrap();
        assert_eq!(n.snoozed_until, None);
        assert_eq!(n.acknowledged_until, now);
    }

    #[test]
    fn intervalo_dentro_de_la_franja_sin_pasar_de_medianoche() {
        let mut s = Settings {
            schedule_mode: ScheduleMode::Interval,
            interval_hours: 4,
            window_start: time("09:00"),
            window_end: time("18:00"),
            ..Default::default()
        };
        assert_eq!(daily_times(&s), ["09:00", "13:00", "17:00"].map(time));
        s.window_start = time("20:00");
        s.window_end = time("23:59");
        assert_eq!(daily_times(&s), [time("20:00")]);
    }

    #[test]
    fn corrige_la_marca_si_el_reloj_estuvo_adelantado() {
        let mut n = note();
        n.acknowledged_until = at("2030-01-01 00:00");
        assert!(heal_clock_jump(&mut n, at("2026-07-05 10:00")));
        assert!(due(&n, &Settings::default(), at("2026-07-07 09:00")).is_some());
        // El cambio de horario atrasa una hora: no se toca.
        n.acknowledged_until = at("2026-07-07 10:00");
        assert!(!heal_clock_jump(&mut n, at("2026-07-07 09:00")));
    }

    #[test]
    fn el_parche_distingue_campo_ausente_de_null() {
        let p: NotePatch = serde_json::from_str(r#"{"title":"a"}"#).unwrap();
        assert!(p.target_at.is_none());
        let p: NotePatch = serde_json::from_str(r#"{"targetAt":null}"#).unwrap();
        assert_eq!(p.target_at, Some(None));
        let p: NotePatch = serde_json::from_str(r#"{"targetAt":"2026-07-10T15:00"}"#).unwrap();
        assert_eq!(p.target_at, Some(Some(at("2026-07-10 15:00"))));
    }

    #[test]
    fn la_configuracion_se_ordena_y_se_valida() {
        let s = Settings {
            days_before: vec![0, 3, 1, 3],
            times: vec![time("16:00"), time("09:00"), time("16:00")],
            ..Default::default()
        }
        .validated()
        .unwrap();
        assert_eq!(s.days_before, [3, 1, 0]);
        assert_eq!(s.times, ["09:00", "16:00"].map(time));
        let bad = Settings {
            times: vec![],
            ..Default::default()
        };
        assert!(bad.validated().is_err());
        let bad = Settings {
            days_before: vec![400],
            ..Default::default()
        };
        assert!(bad.validated().is_err());
    }
}
