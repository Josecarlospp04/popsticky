// Solo desarrollo: permite ver la interfaz en un navegador normal, sin Tauri.
// http://localhost:1420/?window=main | float-1 | alert-1
import { mockIPC, mockWindows } from "@tauri-apps/api/mocks";
import { emit } from "@tauri-apps/api/event";
import { inDays } from "../lib/time";
import type { Note, NotePatch, Settings } from "../types";

const now = new Date();
const base = { status: "active", pinned: false, floating: false, createdAt: "", updatedAt: "", nextReminderAt: null, due: null } as const;

let notes: Note[] = [
  { ...base, id: "1", title: "Renovar el seguro del auto", body: "Llamar antes de las 5.\nPedir cotización con y sin deducible.\nLlevar la póliza anterior.", color: "yellow", reminders: [{ id: "r1", kind: "once", at: inDays(1, 15, now) }], nextTargetAt: inDays(1, 15, now), pinned: true, nextReminderAt: inDays(1, 9, now) },
  { ...base, id: "2", title: "", body: "Comprar café, filtros y pan", color: "mint", reminders: [], nextTargetAt: null },
  { ...base, id: "3", title: "Entrega del informe trimestral para la junta directiva y anexos", body: "Texto largo. ".repeat(60), color: "graphite", reminders: [{ id: "r2", kind: "once", at: inDays(3, 10, now) }], nextTargetAt: inDays(3, 10, now), nextReminderAt: inDays(1, 9, now) },
  { ...base, id: "4", title: "Cumpleaños de Ana", body: "Reservar mesa", color: "pink", reminders: [{ id: "r3", kind: "once", at: inDays(7, 20, now) }], nextTargetAt: inDays(7, 20, now) },
  { ...base, id: "5", title: "Sacar la basura", body: "Reciclaje también", color: "lavender", reminders: [{ id: "r4", kind: "weekly", weekdays: [1, 4], time: "08:00" }], nextTargetAt: inDays(4, 8, now), due: { at: inDays(0, 8, now), target: inDays(0, 8, now), reminder: { id: "r5", kind: "weekly", weekdays: [1, 4], time: "08:00" } } },
  { ...base, id: "7", title: "Pagar la renta", body: "", color: "yellow", reminders: [{ id: "r6", kind: "monthly", day: 31, time: "09:00" }, { id: "r7", kind: "once", at: inDays(9, 15, now) }, { id: "r8", kind: "weekly", weekdays: [5], time: "10:00" }], nextTargetAt: inDays(8, 9, now) },
  { ...base, id: "6", title: "Pagar la luz", body: "", color: "sky", reminders: [{ id: "r9", kind: "once", at: inDays(-2, 9, now) }], nextTargetAt: inDays(-2, 9, now) },
];
let settings: Settings = {
  daysBefore: [3, 1, 0], scheduleMode: "fixed", times: ["09:00", "16:00"], intervalHours: 3,
  windowStart: "09:00", windowEnd: "18:00", notifyAtTarget: true, sound: true, snoozeEnabled: true, autostart: false,
};

export function installPreview() {
  mockWindows(new URLSearchParams(location.search).get("window") ?? "main");
  mockIPC(
    async (cmd, payload) => {
      const { id, patch, settings: next } = (payload ?? {}) as { id: string; patch: NotePatch; settings: Settings };
      const changed = () => void emit("notes-changed");
      switch (cmd) {
        case "get_notes":
          return structuredClone(notes);
        case "get_note":
          return structuredClone(notes.find((n) => n.id === id));
        case "create_note": {
          const note: Note = { ...base, id: crypto.randomUUID(), title: "", body: "", color: "yellow", reminders: [], nextTargetAt: null, ...patch };
          notes = [...notes, note];
          changed();
          return note;
        }
        case "update_note":
          notes = notes.map((n) => (n.id === id ? { ...n, ...patch } : n));
          return changed();
        case "delete_note":
          notes = notes.filter((n) => n.id !== id);
          return changed();
        case "discard_if_blank":
          notes = notes.filter((n) => n.id !== id || n.title || n.body || n.reminders.length);
          return changed();
        case "get_settings":
          return settings;
        case "save_settings":
          return (settings = next);
        default:
          return null;
      }
    },
    { shouldMockEvents: true },
  );
}
