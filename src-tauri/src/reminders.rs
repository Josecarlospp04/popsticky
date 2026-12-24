//! Motor de recordatorios. Funciones puras: reciben la hora, no la consultan.

use std::collections::BTreeSet;

use chrono::{Datelike, Duration, Months, NaiveDateTime, NaiveTime};

use crate::model::{Due, Note, Reminder, Rule, ScheduleMode, Settings, Snooze};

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

/// Las repeticiones alrededor de `now`: suficientes para hallar la anterior y la siguiente.
fn around(rule: &Rule, now: NaiveDateTime) -> Vec<NaiveDateTime> {
    let today = now.date();
    match rule {
        Rule::Once { at } => vec![*at],
        Rule::Weekly { weekdays, time } => (-7..=7)
            .filter_map(|d| today.checked_add_signed(Duration::days(d)))
            .filter(|date| weekdays.contains(&(date.weekday().number_from_monday() as u8)))
            .map(|date| date.and_time(*time))
            .collect(),
        Rule::Monthly { day, time } => {
            let first = today.with_day(1).unwrap_or(today);
            [
                first.checked_sub_months(Months::new(1)),
                Some(first),
                first.checked_add_months(Months::new(1)),
            ]
            .into_iter()
            .flatten()
            .filter_map(|month| {
                let last = u32::from(month.num_days_in_month());
                month.with_day((*day).min(last))
            })
            .map(|date| date.and_time(*time))
            .collect()
        }
    }
}

/// Momentos de aviso de una regla, cada uno con la fecha de la que avisa.
/// Los días de anticipación solo valen para fechas concretas.
fn alerts(
    rule: &Rule,
    settings: &Settings,
    now: NaiveDateTime,
) -> Vec<(NaiveDateTime, NaiveDateTime)> {
    match rule {
        Rule::Once { at } => occurrences(*at, settings)
            .into_iter()
            .map(|when| (when, *at))
            .collect(),
        _ => around(rule, now).into_iter().map(|at| (at, at)).collect(),
    }
}

/// Aviso pendiente de un recordatorio. Si se perdieron varios, cuenta solo el último.
fn due_reminder(reminder: &Reminder, settings: &Settings, now: NaiveDateTime) -> Option<Due> {
    let snoozed = reminder
        .snooze
        .filter(|s| s.until <= now)
        .map(|s| (s.until, s.target));
    let regular = || {
        alerts(&reminder.rule, settings, now)
            .into_iter()
            .filter(|(at, _)| *at > reminder.acknowledged_until && *at <= now)
            .max()
    };
    snoozed.or_else(regular).map(|(at, target)| Due {
        at,
        target,
        reminder: reminder.clone(),
    })
}

/// Aviso que la nota debe mostrar ahora: el más antiguo sin responder.
pub fn due(note: &Note, settings: &Settings, now: NaiveDateTime) -> Option<Due> {
    note.reminders
        .iter()
        .filter(|_| note.can_remind())
        .filter_map(|r| due_reminder(r, settings, now))
        .min_by_key(|d| d.at)
}

/// "Entendido" o "Posponer" para un recordatorio. Los demás de la nota no cambian.
pub fn answer(
    note: &mut Note,
    reminder_id: &str,
    settings: &Settings,
    snooze: Option<Duration>,
    now: NaiveDateTime,
) {
    // Si ya no está, se quitó desde el panel con la alerta abierta: no hay nada que anotar.
    let Some(reminder) = note.reminders.iter_mut().find(|r| r.id == reminder_id) else {
        return;
    };
    // Un cambio de configuración pudo quitar el aviso pendiente; posponer debe cumplirse igual.
    let target = due_reminder(reminder, settings, now).map_or(now, |d| d.target);
    reminder.acknowledge(now);
    reminder.snooze = snooze.map(|delay| Snooze {
        until: now + delay,
        target,
    });
}

/// Una regla global nueva no debe disparar horas que ya pasaron hoy,
/// pero un aviso que ya estaba pendiente no se pierde.
pub fn settings_changed(note: &mut Note, old: &Settings, now: NaiveDateTime) {
    for reminder in &mut note.reminders {
        if due_reminder(reminder, old, now).is_none() {
            reminder.acknowledged_until = reminder.acknowledged_until.max(now);
        }
    }
}

/// Próximo aviso futuro, para mostrarlo en la interfaz.
pub fn next(note: &Note, settings: &Settings, now: NaiveDateTime) -> Option<NaiveDateTime> {
    if !note.can_remind() {
        return None;
    }
    note.reminders
        .iter()
        .flat_map(|r| {
            alerts(&r.rule, settings, now)
                .into_iter()
                .map(|(at, _)| at)
                .chain(r.snooze.map(|s| s.until))
        })
        .filter(|at| *at > now)
        .min()
}

/// La fecha que importa ahora: la próxima o, si todas pasaron, la última.
pub fn next_target(note: &Note, now: NaiveDateTime) -> Option<NaiveDateTime> {
    let dates = || note.reminders.iter().flat_map(|r| around(&r.rule, now));
    dates().filter(|at| *at >= now).min().or(dates().max())
}

/// Si el reloj del equipo estuvo adelantado y se corrigió, la marca de avisos vistos
/// quedaría en el futuro y silenciaría la nota. Devuelve `true` si hubo que corregirla.
/// El margen evita reaccionar al cambio de horario.
pub fn heal_clock_jump(note: &mut Note, now: NaiveDateTime) -> bool {
    let mut healed = false;
    for reminder in &mut note.reminders {
        if reminder.acknowledged_until > now + Duration::hours(2) {
            reminder.acknowledged_until = now;
            healed = true;
        }
    }
    healed
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::{NotePatch, NoteStatus, ReminderInput};

    fn at(s: &str) -> NaiveDateTime {
        NaiveDateTime::parse_from_str(s, "%Y-%m-%d %H:%M").unwrap()
    }

    fn time(s: &str) -> NaiveTime {
        NaiveTime::parse_from_str(s, "%H:%M").unwrap()
    }

    const CREATED: &str = "2026-07-01 12:00";

    fn once(s: &str) -> Rule {
        Rule::Once { at: at(s) }
    }

    fn weekly(day: u8, hhmm: &str) -> Rule {
        Rule::Weekly {
            weekdays: vec![day],
            time: time(hhmm),
        }
    }

    fn monthly(day: u32) -> Rule {
        Rule::Monthly {
            day,
            time: time("09:00"),
        }
    }

    /// Nota creada el miércoles 1 de julio de 2026. Los recordatorios se llaman "0", "1"…
    fn with(rules: Vec<Rule>) -> Note {
        let mut n = Note::new("n".into(), at(CREATED));
        set(&mut n, rules, CREATED);
        n
    }

    fn set(n: &mut Note, rules: Vec<Rule>, now: &str) {
        let inputs = rules
            .into_iter()
            .enumerate()
            .map(|(i, rule)| ReminderInput {
                id: i.to_string(),
                rule,
            })
            .collect();
        let patch = NotePatch {
            reminders: Some(inputs),
            ..Default::default()
        };
        n.apply(patch, at(now)).unwrap();
    }

    fn dismiss(n: &mut Note, id: &str, now: &str) {
        answer(n, id, &Settings::default(), None, at(now));
    }

    fn snooze(n: &mut Note, id: &str, now: &str) {
        answer(
            n,
            id,
            &Settings::default(),
            Some(Duration::minutes(15)),
            at(now),
        );
    }

    fn due_id(n: &Note, now: &str) -> Option<String> {
        super::due(n, &Settings::default(), at(now)).map(|d| d.reminder.id)
    }

    /// Momento del aviso pendiente.
    fn due(n: &Note, s: &Settings, now: NaiveDateTime) -> Option<NaiveDateTime> {
        super::due(n, s, now).map(|d| d.at)
    }

    /// Nota para el viernes 10 a las 15:00. Reglas: 3, 1 y 0 días, 09:00 y 16:00.
    fn note() -> Note {
        with(vec![once("2026-07-10 15:00")])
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
        dismiss(&mut n, "0", "2026-07-07 09:00");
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
        dismiss(&mut n, "0", "2026-07-09 17:00");
        assert_eq!(due(&n, &s, now), None);
    }

    #[test]
    fn posponer_vuelve_a_avisar_al_cumplirse_el_plazo() {
        let s = Settings::default();
        let mut n = note();
        snooze(&mut n, "0", "2026-07-07 09:01");
        assert_eq!(due(&n, &s, at("2026-07-07 09:15")), None);
        assert_eq!(
            next(&n, &s, at("2026-07-07 09:15")),
            Some(at("2026-07-07 09:16"))
        );
        assert!(due(&n, &s, at("2026-07-07 09:16")).is_some());
        dismiss(&mut n, "0", "2026-07-07 09:17");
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
        n.reminders.clear();
        assert_eq!(due(&n, &s, now), None);
    }

    #[test]
    fn una_nota_nueva_no_dispara_avisos_ya_pasados() {
        let s = Settings::default();
        let mut n = Note::new("n".into(), at("2026-07-10 10:00"));
        set(&mut n, vec![once("2026-07-10 15:00")], "2026-07-10 10:00");
        assert_eq!(due(&n, &s, at("2026-07-10 10:01")), None);
        assert_eq!(
            next(&n, &s, at("2026-07-10 10:01")),
            Some(at("2026-07-10 15:00"))
        );
    }

    #[test]
    fn varias_fechas_avisan_cada_una() {
        let s = Settings::default();
        let mut n = with(vec![once("2026-07-10 15:00"), once("2026-09-20 11:00")]);
        let d = super::due(&n, &s, at("2026-07-10 15:00")).unwrap();
        assert_eq!(d.target, at("2026-07-10 15:00"));
        dismiss(&mut n, "0", "2026-07-10 16:01");
        assert_eq!(
            next(&n, &s, at("2026-07-10 16:01")),
            Some(at("2026-09-17 09:00"))
        );
        let d = super::due(&n, &s, at("2026-09-19 09:00")).unwrap();
        assert_eq!(d.target, at("2026-09-20 11:00"));
    }

    #[test]
    fn responder_un_recordatorio_no_toca_a_los_demas() {
        // Miércoles 8: uno a las 09:00 y otro a las 09:10.
        let rules = || vec![weekly(3, "09:00"), weekly(3, "09:10")];
        let mut n = with(rules());
        dismiss(&mut n, "0", "2026-07-08 09:20");
        assert_eq!(due_id(&n, "2026-07-08 09:20").as_deref(), Some("1"));

        // Posponer el primero y confirmar el segundo: el primero vuelve.
        let mut n = with(rules());
        snooze(&mut n, "0", "2026-07-08 09:05");
        dismiss(&mut n, "1", "2026-07-08 09:11");
        assert_eq!(due_id(&n, "2026-07-08 09:19"), None);
        assert_eq!(due_id(&n, "2026-07-08 09:20").as_deref(), Some("0"));

        // Posponer los dos: vuelven los dos.
        let mut n = with(rules());
        snooze(&mut n, "0", "2026-07-08 09:05");
        snooze(&mut n, "1", "2026-07-08 09:11");
        assert_eq!(due_id(&n, "2026-07-08 09:30").as_deref(), Some("0"));
        dismiss(&mut n, "0", "2026-07-08 09:30");
        assert_eq!(due_id(&n, "2026-07-08 09:30").as_deref(), Some("1"));
    }

    #[test]
    fn semanal_avisa_cada_lunes_solo_a_su_hora() {
        let s = Settings::default();
        let mut n = with(vec![weekly(1, "08:30")]);
        assert_eq!(next(&n, &s, at(CREATED)), Some(at("2026-07-06 08:30")));
        assert_eq!(due(&n, &s, at("2026-07-06 08:29")), None);
        for monday in ["2026-07-06 08:30", "2026-07-13 08:30", "2026-07-20 08:30"] {
            assert_eq!(due(&n, &s, at(monday)), Some(at(monday)));
            dismiss(&mut n, "0", monday);
            assert_eq!(due(&n, &s, at(monday) + Duration::hours(30)), None);
        }
    }

    #[test]
    fn semanal_con_un_solo_dia_mira_una_semana_completa() {
        let s = Settings::default();
        let n = with(vec![weekly(1, "08:30")]);
        // Lunes antes de la hora: el último aviso fue hace siete días.
        assert_eq!(
            due(&n, &s, at("2026-07-13 08:00")),
            Some(at("2026-07-06 08:30"))
        );
        // Lunes después de la hora: el próximo es dentro de siete días.
        assert_eq!(
            next(&n, &s, at("2026-07-13 09:00")),
            Some(at("2026-07-20 08:30"))
        );
    }

    #[test]
    fn mensual_avisa_el_primero_y_ajusta_los_meses_cortos() {
        let s = Settings::default();
        let n = with(vec![monthly(1)]);
        assert_eq!(
            next(&n, &s, at("2026-12-15 12:00")),
            Some(at("2027-01-01 09:00"))
        );
        assert_eq!(
            due(&n, &s, at("2026-08-01 09:00")),
            Some(at("2026-08-01 09:00"))
        );
        let n = with(vec![monthly(31)]);
        assert_eq!(
            next(&n, &s, at("2026-09-10 00:00")),
            Some(at("2026-09-30 09:00"))
        );
        assert_eq!(
            next(&n, &s, at("2026-09-30 09:00")),
            Some(at("2026-10-31 09:00"))
        );
        assert_eq!(
            next(&n, &s, at("2027-01-31 10:00")),
            Some(at("2027-02-28 09:00"))
        );
    }

    #[test]
    fn la_fecha_mostrada_es_la_proxima_o_la_ultima_si_todas_pasaron() {
        let n = with(vec![once("2026-07-10 15:00"), once("2026-07-20 10:00")]);
        assert_eq!(
            next_target(&n, at("2026-07-12 00:00")),
            Some(at("2026-07-20 10:00"))
        );
        assert_eq!(
            next_target(&n, at("2026-08-01 00:00")),
            Some(at("2026-07-20 10:00"))
        );
    }

    #[test]
    fn editar_la_lista_solo_reinicia_lo_que_cambio() {
        let (a, b) = (weekly(3, "09:00"), weekly(3, "09:10"));
        // Agregar otro no borra lo pospuesto.
        let mut n = with(vec![a.clone()]);
        snooze(&mut n, "0", "2026-07-08 09:05");
        set(&mut n, vec![a.clone(), b.clone()], "2026-07-08 09:06");
        assert_eq!(due_id(&n, "2026-07-08 09:20").as_deref(), Some("1"));
        dismiss(&mut n, "1", "2026-07-08 09:20");
        assert_eq!(due_id(&n, "2026-07-08 09:20").as_deref(), Some("0"));

        // Quitar uno pendiente no marca el otro como visto.
        let mut n = with(vec![a.clone(), b]);
        set(&mut n, vec![a.clone()], "2026-07-08 09:20");
        assert_eq!(due_id(&n, "2026-07-08 09:20").as_deref(), Some("0"));

        // Uno nuevo no dispara una hora pasada, aunque haya otro pendiente.
        let mut n = with(vec![a.clone()]);
        set(&mut n, vec![a, weekly(3, "08:00")], "2026-07-08 10:00");
        dismiss(&mut n, "0", "2026-07-08 10:00");
        assert_eq!(due_id(&n, "2026-07-08 10:00"), None);
    }

    #[test]
    fn una_regla_global_nueva_no_dispara_horas_pasadas_ni_pierde_lo_pendiente() {
        let old = Settings::default();
        let new = Settings {
            times: vec![time("08:00")],
            ..Settings::default()
        };
        let now = at("2026-07-07 08:30");
        let mut n = note();
        settings_changed(&mut n, &old, now);
        assert_eq!(due(&n, &new, now), None);

        let now = at("2026-07-07 09:30");
        let mut n = note();
        settings_changed(&mut n, &old, now);
        assert!(due(&n, &old, now).is_some());
    }

    #[test]
    fn rechaza_recordatorios_imposibles() {
        for json in [
            r#"[{"id":"x","kind":"weekly","weekdays":[],"time":"09:00"}]"#,
            r#"[{"id":"x","kind":"weekly","weekdays":[8],"time":"09:00"}]"#,
            r#"[{"id":"x","kind":"monthly","day":0,"time":"09:00"}]"#,
            r#"[{"id":"x","kind":"once","at":"0002-01-01T09:00"}]"#,
            r#"[{"id":"x","kind":"monthly","day":1,"time":"09:00"},{"id":"x","kind":"monthly","day":2,"time":"09:00"}]"#,
        ] {
            let patch = NotePatch {
                reminders: Some(serde_json::from_str(json).unwrap()),
                ..Default::default()
            };
            let r = note().apply(patch, at(CREATED));
            assert!(r.is_err(), "{json}");
        }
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
        n.reminders[0].acknowledged_until = at("2030-01-01 00:00");
        assert!(heal_clock_jump(&mut n, at("2026-07-05 10:00")));
        assert!(due(&n, &Settings::default(), at("2026-07-07 09:00")).is_some());
        // El cambio de horario atrasa una hora: no se toca.
        n.reminders[0].acknowledged_until = at("2026-07-07 10:00");
        assert!(!heal_clock_jump(&mut n, at("2026-07-07 09:00")));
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
