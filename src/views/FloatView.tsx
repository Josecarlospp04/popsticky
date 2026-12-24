import { Palette, Pin, X } from "lucide-react";
import { getCurrentWindow } from "@tauri-apps/api/window";
import { useCallback, useEffect, useState } from "react";
import { ColorPicker } from "../components/ColorPicker";
import { api } from "../lib/api";
import { run, showError } from "../lib/errors";
import { useDraft, useNote } from "../lib/hooks";
import { countdown } from "../lib/time";
import type { Note } from "../types";

export function FloatView({ id }: { id: string }) {
  const note = useNote(id);
  return note && <FloatNote note={note} />;
}

function FloatNote({ note }: { note: Note }) {
  const { draft, change, flush } = useDraft(note);
  const [picking, setPicking] = useState(false);
  const { id } = note;

  const close = useCallback(async () => {
    if (await flush()) await api.closeFloat(id);
  }, [flush, id]);

  // Alt+F4 llega desde Rust, para guardar lo último escrito antes de cerrar.
  useEffect(() => {
    const unlisten = getCurrentWindow().listen("float-close-requested", () => run(close()));
    unlisten.catch(showError);
    return () => void unlisten.then((stop) => stop(), () => {});
  }, [close]);

  return (
    <main data-color={note.color} className="flex min-h-0 flex-1 flex-col">
      <header data-tauri-drag-region className="strip flex h-9 shrink-0 cursor-move items-center pr-0.5 pl-3">
        <span className="pointer-events-none min-w-0 flex-1 truncate text-xs font-semibold">
          {note.nextTargetAt && note.status === "active" && countdown(note.nextTargetAt, new Date())}
        </span>
        <button type="button" className="icon-btn" aria-label="Cambiar color" title="Color" aria-expanded={picking} onClick={() => setPicking(!picking)}>
          <Palette size={16} />
        </button>
        <button
          type="button"
          className="icon-btn"
          aria-label="Mantener encima"
          aria-pressed={note.pinned}
          title={note.pinned ? "Dejar de mantener encima" : "Mantener encima"}
          onClick={() => run(api.updateNote(note.id, { pinned: !note.pinned }))}
        >
          <Pin size={16} fill={note.pinned ? "currentColor" : "none"} />
        </button>
        <button
          type="button"
          className="icon-btn"
          aria-label="Cerrar nota flotante"
          title="Cerrar (la nota se conserva)"
          onClick={() => run(close())}
        >
          <X size={17} />
        </button>
      </header>
      {picking && (
        <div className="px-3 pt-2">
          <ColorPicker
            value={note.color}
            onChange={(color) => {
              setPicking(false);
              run(api.updateNote(note.id, { color }));
            }}
          />
        </div>
      )}
      <input
        value={draft.title}
        onChange={(e) => change({ title: e.target.value })}
        placeholder="Título"
        aria-label="Título"
        maxLength={120}
        className="shrink-0 px-3 pt-2 font-bold outline-none"
      />
      <textarea
        autoFocus
        value={draft.body}
        onChange={(e) => change({ body: e.target.value })}
        placeholder="Escribe aquí…"
        aria-label="Contenido"
        className="min-h-0 flex-1 resize-none px-3 py-1.5 text-sm leading-relaxed outline-none"
      />
    </main>
  );
}
