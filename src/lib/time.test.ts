import { expect, test } from "vitest";
import { countdown, inDays, toInputValue } from "./time";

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

test("cerca de medianoche cuenta horas, no un día", () => {
  expect(countdown("2026-07-08T00:30", new Date("2026-07-07T23:30"))).toBe("Falta 1 hora");
});

test("las fechas rápidas usan hora local y cruzan de mes", () => {
  expect(inDays(1, 9, new Date("2026-07-31T22:00"))).toBe("2026-08-01T09:00");
  expect(toInputValue(new Date("2026-01-02T03:04"))).toBe("2026-01-02T03:04");
});
