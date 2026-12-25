import { expect, test } from "vitest";
import type { Reminder } from "../types";
import { countdown, describeRepeat, inDays, isOverdue, summarize, toInputValue } from "./time";

const now = new Date("2026-07-07T09:00");

test.each([
  ["2026-07-10T15:00", "Faltan 3 días"],
  ["2026-07-08T15:00", "Falta 1 día"],
  ["2026-07-07T11:15", "Faltan 2 h 15 min"],
  ["2026-07-07T10:00", "Falta 1 hora"],
  ["2026-07-07T09:01", "Falta 1 minuto"],
  ["2026-07-07T09:00", "Es ahora"],
  ["2026-07-07T07:00", "Venció hace 2 horas"],
  ["2026-07-05T09:00", "Venció hace 2 días"],
])("%s se lee %s", (target, text) => {
  expect(countdown(target, now)).toBe(text);
});

test("vence un minuto después de la hora, igual que el texto", () => {
  expect(isOverdue("2026-07-07T09:01", now)).toBe(false);
  expect(isOverdue("2026-07-07T09:00", now)).toBe(false);
  expect(isOverdue("2026-07-07T08:59", now)).toBe(true);
});

test("cerca de medianoche cuenta horas, no un día", () => {
  expect(countdown("2026-07-08T00:30", new Date("2026-07-07T23:30"))).toBe("Falta 1 hora");
});

test("las fechas rápidas usan hora local y cruzan de mes", () => {
  expect(inDays(1, 9, new Date("2026-07-31T22:00"))).toBe("2026-08-01T09:00");
  expect(toInputValue(new Date("2026-01-02T03:04"))).toBe("2026-01-02T03:04");
});

test("describe las repeticiones", () => {
  const time = "09:00";
  expect(describeRepeat({ kind: "weekly", weekdays: [1], time })).toBe("Cada lunes");
  expect(describeRepeat({ kind: "weekly", weekdays: [1, 3, 5], time })).toBe("Cada lunes, miércoles y viernes");
  expect(describeRepeat({ kind: "weekly", weekdays: [1, 2, 3, 4, 5, 6, 7], time })).toBe("Todos los días");
  expect(describeRepeat({ kind: "monthly", day: 1, time })).toBe("El día 1 de cada mes");
});

test("la tarjeta resume uno o varios recordatorios", () => {
  const weekly: Reminder = { id: "r", kind: "weekly", weekdays: [1], time: "09:00" };
  const nextTargetAt = "2026-07-13T09:00";
  expect(summarize({ reminders: [], nextTargetAt: null }, now)).toBe("");
  expect(summarize({ reminders: [weekly], nextTargetAt }, now)).toBe("Cada lunes, 09:00");
  expect(summarize({ reminders: [weekly, weekly], nextTargetAt }, now)).toMatch(/2 avisos$/);
});
