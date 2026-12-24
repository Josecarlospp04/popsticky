import { X } from "lucide-react";
import { useEffect, useRef } from "react";
import { api } from "../lib/api";
import { run } from "../lib/errors";
import { useDraft } from "../lib/hooks";
import { formatDate } from "../lib/time";
import type { Note } from "../types";
import { ColorPicker } from "./ColorPicker";
import { ErrorBar } from "./ErrorBar";
import { ReminderList } from "./ReminderList";

interface Props {
  note: Note;
  now: Date;
  onClose: () => void;
}

export function NoteEditor({ note, now, onClose }: Props) {
  const dialog = useRef<HTMLDialogElement>(null);
  const body = useRef<HTMLTextAreaElement>(null);
  const { draft, change, flush } = useDraft(note);

  useEffect(() => {
    const el = dialog.current;
    if (el && !el.open) el.showModal();
    // showModal enfoca el primer botón; lo que se quiere es escribir.
    const text = body.current;
    text?.focus();
    text?.setSelectionRange(text.value.length, text.value.length);
  }, []);

  const close = async () => {
    if (!(await flush())) return;
    dialog.current?.close(); // Devuelve el foco a la nota desde la que se abrió.
    onClose();
    run(api.discardIfBlank(note.id));
  };

  return (
    <dialog
      ref={dialog}
      data-color={note.color}
      aria-label="Editar nota"
      onCancel={(e) => {
        e.preventDefault();
        void close();
      }}
      onClick={(e) => e.target === dialog.current && void close()}
      className="m-auto h-[min(640px,94vh)] w-[min(580px,94vw)] overflow-hidden rounded-sm shadow-2xl backdrop:bg-ink/45"
    >
      <div className="flex h-full flex-col">
        <header className="strip flex h-12 shrink-0 items-center justify-between pr-2 pl-4">
          <ColorPicker value={note.color} onChange={(color) => run(api.updateNote(note.id, { color }))} />
          <button type="button" className="icon-btn" aria-label="Cerrar editor" title="Cerrar" onClick={() => void close()}>
            <X size={20} />
          </button>
        </header>
        <ErrorBar />
        <input
          value={draft.title}
          onChange={(e) => change({ title: e.target.value })}
          placeholder="Título (opcional)"
          aria-label="Título"
          maxLength={120}
          className="shrink-0 px-5 pt-4 text-xl font-bold outline-none"
        />
        <textarea
          ref={body}
          value={draft.body}
          onChange={(e) => change({ body: e.target.value })}
          placeholder="Escribe aquí…"
          aria-label="Contenido"
          className="min-h-0 flex-1 resize-none px-5 py-3 text-base leading-relaxed outline-none"
        />
        <footer className="shrink-0 space-y-2 border-t border-current/20 px-5 py-3">
          <ReminderList value={draft.reminders} onChange={(reminders) => change({ reminders })} />
          <p className="text-sm">{reminderHint(note, now)}</p>
        </footer>
      </div>
    </dialog>
  );
}

function reminderHint(note: Note, now: Date) {
  if (note.status === "completed") return "Nota completada: no enviará avisos.";
  if (note.reminders.length === 0) return "Agrega un recordatorio para recibir avisos.";
  if (note.nextReminderAt) return `Próximo aviso: ${formatDate(note.nextReminderAt, now)}`;
  return "No quedan avisos: todas las fechas ya pasaron.";
}
