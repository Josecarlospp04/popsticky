import { emit } from "@tauri-apps/api/event";
import { clearMocks, mockIPC, mockWindows } from "@tauri-apps/api/mocks";
import { cleanup, render, screen, waitFor } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { afterEach, beforeEach, expect, test, vi } from "vitest";
import type { Note, Settings } from "../types";
import { NoteCard } from "../components/NoteCard";
import { AlertView } from "./AlertView";
import { Board, sortNotes } from "./Board";
import { FloatView } from "./FloatView";
import { resizeTimes, SettingsView } from "./SettingsView";

const note: Note = {
  id: "a", title: "Seguro", body: "Llamar", color: "mint", reminders: [{ id: "r1", kind: "once", at: "2030-01-10T10:00" }], status: "active",
  pinned: false, floating: false, createdAt: "", updatedAt: "2026-01-01", nextReminderAt: null, nextTargetAt: "2030-01-10T10:00", due: null,
};
const settings: Settings = {
  daysBefore: [3, 1, 0], scheduleMode: "fixed", times: ["09:00", "16:00"], intervalHours: 3,
  windowStart: "09:00", windowEnd: "18:00", notifyAtTarget: true, sound: false, snoozeEnabled: true, autostart: false,
};

let calls: { cmd: string; args: any }[];
let replies: Record<string, (args: any) => unknown>;
const sent = (cmd: string) => calls.filter((c) => c.cmd === cmd).map((c) => c.args);

beforeEach(() => {
  calls = [];
  replies = {
    get_notes: () => [note],
    get_note: () => note,
    get_settings: () => settings,
    save_settings: (a) => a.settings,
    create_note: () => ({ ...note, id: "nueva", title: "", body: "", reminders: [], nextTargetAt: null }),
  };
  // jsdom no implementa showModal.
  HTMLDialogElement.prototype.showModal = function () { this.open = true; };
  HTMLDialogElement.prototype.close = function () { this.open = false; };
  mockWindows("main");
  mockIPC((cmd, args) => {
    calls.push({ cmd, args });
    return replies[cmd]?.(args) ?? null;
  }, { shouldMockEvents: true });
});
afterEach(async () => {
  cleanup();
  // Dejar de escuchar eventos es asíncrono: debe terminar antes de quitar los simulacros.
  await new Promise((r) => setTimeout(r));
  clearMocks();
});

test("la alerta muestra la nota y sus botones llaman al comando correcto", async () => {
  render(<AlertView id="a" />);
  await screen.findByRole("heading", { name: "Seguro" });
  expect(document.body).toBe(document.activeElement);
  await userEvent.click(screen.getByRole("button", { name: "Posponer 1 hora" }));
  expect(sent("snooze_reminder")).toEqual([{ id: "a", reminderId: "r1", minutes: 60 }]);
});

test("si falla un botón de la alerta, se puede volver a intentar", async () => {
  replies.dismiss_reminder = () => { throw new Error("disco lleno"); };
  render(<AlertView id="a" />);
  const ok = await screen.findByRole("button", { name: "Entendido" });
  await userEvent.click(ok);
  await waitFor(() => expect(ok).toHaveProperty("disabled", false));
});

test("la alerta de un recordatorio semanal dice cuándo se repite", async () => {
  const target = "2026-07-06T08:30:00";
  const reminder = { id: "r1", kind: "weekly", weekdays: [1], time: "08:30" } as const;
  replies.get_note = () => ({ ...note, reminders: [reminder], due: { at: target, target, reminder } });
  render(<AlertView id="a" />);
  await screen.findByText("Cada lunes");
  // Completar apagaría todas las repeticiones.
  expect(screen.queryByRole("button", { name: "Completar" })).toBeNull();
});

test("agregar varios recordatorios seguidos los guarda todos juntos", async () => {
  render(<Board />);
  await userEvent.click(await screen.findByRole("button", { name: /^Editar/ }));
  await userEvent.click(screen.getByRole("button", { name: "Fecha" }));
  await userEvent.click(screen.getByRole("button", { name: "Cada semana" }));
  await userEvent.click(screen.getByRole("button", { name: "Cada mes" }));
  await userEvent.click(screen.getByRole("button", { name: "Cerrar editor" }));
  await waitFor(() => expect(sent("discard_if_blank")).toHaveLength(1));
  const saved = sent("update_note").at(-1).patch.reminders;
  expect(saved.map((r: { kind: string }) => r.kind)).toEqual(["once", "once", "weekly", "monthly"]);
  expect(new Set(saved.map((r: { id: string }) => r.id)).size).toBe(4);
  expect(saved[0]).toEqual(note.reminders[0]);
});

test("la alerta responde al recordatorio que muestra", async () => {
  const [first] = note.reminders;
  const second = { id: "r2", kind: "monthly", day: 1, time: "09:00" } as const;
  const at = "2026-08-01T09:00:00";
  replies.get_note = () => ({ ...note, reminders: [first, second], due: { at, target: at, reminder: second } });
  render(<AlertView id="a" />);
  await screen.findByText("El día 1 de cada mes");
  await userEvent.click(screen.getByRole("button", { name: "Entendido" }));
  expect(sent("dismiss_reminder")).toEqual([{ id: "a", reminderId: "r2" }]);
});

test("un recordatorio semanal siempre conserva al menos un día", async () => {
  replies.get_notes = () => [{ ...note, reminders: [{ id: "r1", kind: "weekly", weekdays: [1], time: "09:00" }] }];
  render(<Board />);
  await userEvent.click(await screen.findByRole("button", { name: /^Editar/ }));
  await userEvent.click(screen.getByRole("button", { name: "lunes" }));
  expect(screen.getByRole("button", { name: "lunes" }).getAttribute("aria-pressed")).toBe("true");
  await userEvent.click(screen.getByRole("button", { name: "jueves" }));
  await waitFor(() =>
    expect(sent("update_note").at(-1)?.patch.reminders).toEqual([{ id: "r1", kind: "weekly", weekdays: [1, 4], time: "09:00" }]),
  );
});

test("la alerta oculta posponer cuando está desactivado", async () => {
  replies.get_settings = () => ({ ...settings, snoozeEnabled: false });
  render(<AlertView id="a" />);
  await screen.findByRole("button", { name: "Entendido" });
  await waitFor(() => expect(screen.queryByRole("button", { name: /Posponer/ })).toBeNull());
});

test("escribir en una nota flotante se guarda solo, y cerrar guarda lo pendiente antes", async () => {
  render(<FloatView id="a" />);
  const body = await screen.findByLabelText("Contenido");
  await userEvent.type(body, " hoy");
  await userEvent.click(screen.getByRole("button", { name: "Cerrar nota flotante" }));
  await waitFor(() => expect(sent("close_float_note")).toHaveLength(1));
  expect(sent("update_note").at(-1)).toEqual({ id: "a", patch: { body: "Llamar hoy" } });
  const order = calls.map((c) => c.cmd);
  expect(order.lastIndexOf("update_note")).toBeLessThan(order.indexOf("close_float_note"));
});

test("un cambio de otra ventana actualiza el texto si aquí no se está editando", async () => {
  render(<FloatView id="a" />);
  await screen.findByDisplayValue("Llamar");
  replies.get_note = () => ({ ...note, body: "Cambiado fuera" });
  await emit("notes-changed");
  await screen.findByDisplayValue("Cambiado fuera");
});

test("eliminar pide confirmación", async () => {
  render(<Board />);
  await userEvent.click(await screen.findByRole("button", { name: "Eliminar nota" }));
  expect(sent("delete_note")).toEqual([]);
  await userEvent.click(screen.getByRole("button", { name: "¿Eliminar?" }));
  expect(sent("delete_note")).toEqual([{ id: "a" }]);
});

test("cerrar una nota nueva vacía la descarta", async () => {
  replies.get_notes = () => [replies.create_note({}) as Note];
  render(<Board />);
  await userEvent.click(await screen.findByRole("button", { name: "Nueva nota" }));
  await userEvent.click(await screen.findByRole("button", { name: "Cerrar editor" }));
  await waitFor(() => expect(sent("discard_if_blank")).toEqual([{ id: "nueva" }]));
});

test("un doble clic en la papelera no borra la nota", async () => {
  render(<Board />);
  await userEvent.dblClick(await screen.findByRole("button", { name: "Eliminar nota" }));
  expect(sent("delete_note")).toEqual([]);
});

test("al abrir una nota se escribe directo, y si no se puede guardar no se cierra ni se descarta", async () => {
  replies.update_note = () => { throw new Error("disco lleno"); };
  render(<Board />);
  await userEvent.click(await screen.findByRole("button", { name: /^Editar/ }));
  await userEvent.keyboard("!");
  expect(screen.getByLabelText("Contenido")).toHaveProperty("value", "Llamar!");
  await userEvent.click(screen.getByRole("button", { name: "Cerrar editor" }));
  await waitFor(() => expect(sent("update_note").length).toBeGreaterThan(0));
  expect(screen.getByLabelText("Contenido")).toHaveProperty("value", "Llamar!");
  expect(sent("discard_if_blank")).toEqual([]);
});

test("Alt+F4 en una nota flotante guarda antes de cerrar", async () => {
  render(<FloatView id="a" />);
  await userEvent.type(await screen.findByLabelText("Contenido"), " ya");
  await emit("float-close-requested");
  await waitFor(() => expect(sent("close_float_note")).toHaveLength(1));
  expect(sent("update_note").at(-1).patch).toEqual({ body: "Llamar ya" });
});

test("un ajuste rechazado se revierte y no bloquea los siguientes", async () => {
  replies.save_settings = (a) => { if (a.settings.autostart) throw new Error("bloqueado"); return a.settings; };
  render(<SettingsView onBack={vi.fn()} />);
  const auto = await screen.findByRole("checkbox", { name: /iniciar sesión/ });
  await userEvent.click(auto);
  await waitFor(() => expect(auto).toHaveProperty("checked", false));
  await userEvent.click(screen.getByRole("checkbox", { name: /sonido/ }));
  await waitFor(() => expect(sent("save_settings").at(-1).settings).toEqual({ ...settings, sound: true }));
});

test("quitar un día guarda la regla completa", async () => {
  render(<SettingsView onBack={vi.fn()} />);
  await userEvent.click(await screen.findByRole("button", { name: "Quitar 3 días antes" }));
  await waitFor(() => expect(sent("save_settings")).toEqual([{ settings: { ...settings, daysBefore: [1, 0] } }]));
});

test("ordena fijadas, luego por fecha", () => {
  const ids = sortNotes([
    { ...note, id: "sin-fecha", nextTargetAt: null },
    { ...note, id: "tarde", nextTargetAt: "2030-02-01T00:00" },
    { ...note, id: "fijada", nextTargetAt: null, pinned: true },
    { ...note, id: "pronto" },
  ]).map((n) => n.id);
  expect(ids).toEqual(["fijada", "pronto", "tarde", "sin-fecha"]);
});

test("cambiar las repeticiones conserva las horas elegidas", () => {
  expect(resizeTimes(["10:30"], 3)).toEqual(["10:30", "09:00", "16:00"]);
  expect(resizeTimes(["10:30", "12:00"], 1)).toEqual(["10:30"]);
});

test.each([
  ["vencida", {}, "2030-01-12T10:00", true],
  ["futura", {}, "2030-01-09T10:00", false],
  ["completada", { status: "completed" }, "2030-01-12T10:00", false],
  ["sin fecha", { nextTargetAt: null }, "2030-01-12T10:00", false],
] as const)("la tarjeta marca como vencida solo lo que toca: %s", (_, patch, now, overdue) => {
  render(<NoteCard note={{ ...note, ...patch }} now={new Date(now)} onOpen={vi.fn()} />);
  expect(screen.getByRole("article").hasAttribute("data-overdue")).toBe(overdue);
});
