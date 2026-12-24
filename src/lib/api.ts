import { invoke } from "@tauri-apps/api/core";
import type { Note, NotePatch, Settings } from "../types";

export const api = {
  getNotes: () => invoke<Note[]>("get_notes"),
  getNote: (id: string) => invoke<Note>("get_note", { id }),
  createNote: (patch: NotePatch = {}) => invoke<Note>("create_note", { patch }),
  updateNote: (id: string, patch: NotePatch) => invoke<Note>("update_note", { id, patch }),
  deleteNote: (id: string) => invoke<void>("delete_note", { id }),
  discardIfBlank: (id: string) => invoke<void>("discard_if_blank", { id }),
  openFloat: (id: string) => invoke<void>("open_float_note", { id }),
  closeFloat: (id: string) => invoke<void>("close_float_note", { id }),
  getSettings: () => invoke<Settings>("get_settings"),
  saveSettings: (settings: Settings) => invoke<Settings>("save_settings", { settings }),
  dismiss: (id: string, reminderId: string) => invoke<void>("dismiss_reminder", { id, reminderId }),
  snooze: (id: string, reminderId: string, minutes: number) =>
    invoke<void>("snooze_reminder", { id, reminderId, minutes }),
  startupWarning: () => invoke<string | null>("get_startup_warning"),
};
