import { listen } from "@tauri-apps/api/event";
import { useCallback, useEffect, useRef, useState } from "react";
import type { Note, NotePatch } from "../types";
import { api } from "./api";
import { showError } from "./errors";

const REFRESH_MS = 30_000;

/** Carga datos y los repite cuando cambian en cualquier ventana, o cada 30 s. */
function useLive<T>(load: () => Promise<T>): T | null {
  const [value, setValue] = useState<T | null>(null);
  useEffect(() => {
    let alive = true;
    let latest = 0;
    const refresh = () => {
      const turn = ++latest;
      load().then(
        // Solo cuenta la respuesta más reciente.
        (v) => alive && turn === latest && setValue(v),
        (e) => alive && showError(e),
      );
    };
    const unlisten = listen("notes-changed", refresh);
    unlisten.catch(showError);
    refresh();
    const timer = setInterval(refresh, REFRESH_MS);
    return () => {
      alive = false;
      clearInterval(timer);
      unlisten.then((stop) => stop(), () => {});
    };
  }, [load]);
  return value;
}

export const useNotes = () => useLive(api.getNotes);
export const useNote = (id: string) => useLive(useCallback(() => api.getNote(id), [id]));

type Draft = Pick<Note, "title" | "body" | "reminders">;

/**
 * Texto y recordatorios editables con guardado automático. `flush` guarda lo pendiente ya y devuelve `false`
 * si no se pudo: en ese caso no hay que cerrar la ventana, o se perdería lo escrito.
 */
export function useDraft(note: Note) {
  const [draft, setDraft] = useState<Draft>({ title: note.title, body: note.body, reminders: note.reminders });
  const pending = useRef<NotePatch>({});
  const saving = useRef(false);
  const queue = useRef(Promise.resolve(true));
  const timer = useRef<number>(undefined);
  const { id, title, body, reminders } = note;

  const flush = useCallback(() => {
    clearTimeout(timer.current);
    const save = async () => {
      const patch = pending.current;
      if (Object.keys(patch).length === 0) return true;
      pending.current = {};
      saving.current = true;
      try {
        await api.updateNote(id, patch);
        return true;
      } catch (e) {
        // Se conserva para el próximo intento, sin pisar lo escrito mientras tanto.
        pending.current = { ...patch, ...pending.current };
        showError(e);
        return false;
      } finally {
        saving.current = false;
      }
    };
    // De uno en uno, para que un guardado viejo no pise a uno nuevo.
    queue.current = queue.current.then(save);
    return queue.current;
  }, [id]);

  const change = (patch: Partial<Draft>) => {
    setDraft((d) => ({ ...d, ...patch }));
    pending.current = { ...pending.current, ...patch };
    clearTimeout(timer.current);
    timer.current = window.setTimeout(flush, 300);
  };

  // Adopta cambios hechos en otra ventana, salvo que aquí haya texto sin guardar.
  useEffect(() => {
    if (!saving.current && Object.keys(pending.current).length === 0) {
      setDraft({ title, body, reminders });
    }
  }, [title, body, reminders]);

  useEffect(() => () => void flush(), [flush]);

  return { draft, change, flush };
}
