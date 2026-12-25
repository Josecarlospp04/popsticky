import { AlarmClock, Check, Pin, PictureInPicture2, RotateCcw } from "lucide-react";
import { api } from "../lib/api";
import { run } from "../lib/errors";
import { countdown, isOverdue, summarize } from "../lib/time";
import type { Note } from "../types";
import { DeleteButton } from "./DeleteButton";

interface Props {
  note: Note;
  now: Date;
  onOpen: () => void;
}

export function NoteCard({ note, now, onOpen }: Props) {
  const done = note.status === "completed";
  const overdue = !done && note.nextTargetAt !== null && isOverdue(note.nextTargetAt, now);
  const update = (patch: Parameters<typeof api.updateNote>[1]) => run(api.updateNote(note.id, patch));

  return (
    <article
      data-color={note.color}
      data-overdue={overdue || undefined}
      className="flex h-60 flex-col overflow-hidden rounded-sm shadow-md data-overdue:ring-3 data-overdue:ring-danger"
    >
      {/* Vencida: márgenes más justos para que la insignia no recorte el texto en tarjetas estrechas. */}
      <header className={`strip flex h-10 shrink-0 items-center justify-between ${overdue ? "gap-1 pr-0.5 pl-1.5" : "gap-2 pr-1 pl-3"}`}>
        <span className="flex min-w-0 items-center gap-1">
          {overdue && (
            // El filo claro separa el rojo de la franja oscura.
            <span aria-hidden className="grid size-4 shrink-0 place-items-center rounded-full bg-danger text-white ring-1 ring-white/70">
              <AlarmClock size={11} strokeWidth={2.5} />
            </span>
          )}
          <span className="truncate text-sm font-semibold">
            {done ? "Completada" : note.nextTargetAt ? countdown(note.nextTargetAt, now) : ""}
          </span>
        </span>
        <button
          type="button"
          className="icon-btn"
          aria-label="Fijar nota"
          aria-pressed={note.pinned}
          title={note.pinned ? "Quitar de arriba" : "Fijar arriba"}
          onClick={() => update({ pinned: !note.pinned })}
        >
          <Pin size={17} fill={note.pinned ? "currentColor" : "none"} />
        </button>
      </header>

      <button
        type="button"
        onClick={onOpen}
        aria-label={`Editar ${note.title || note.body.slice(0, 40) || "nota vacía"}`}
        className="flex min-h-0 flex-1 flex-col overflow-hidden px-3 pt-2.5 text-left -outline-offset-2!"
      >
        {note.title && <span className="line-clamp-2 w-full shrink-0 text-base font-bold break-words">{note.title}</span>}
        <span className={`mt-0.5 w-full text-sm leading-relaxed break-words whitespace-pre-wrap ${note.title ? "line-clamp-3" : "line-clamp-5"}`}>
          {note.body || (note.title ? "" : "Nota vacía")}
        </span>
      </button>

      <footer className="flex h-10 shrink-0 items-center gap-0.5 pr-1 pl-3">
        <span className="min-w-0 flex-1 truncate text-xs opacity-80" title={summarize(note, now)}>
          {summarize(note, now)}
        </span>
        <button type="button" className="icon-btn" aria-label="Abrir como nota flotante" title="Nota flotante" onClick={() => run(api.openFloat(note.id))}>
          <PictureInPicture2 size={17} />
        </button>
        <button
          type="button"
          className="icon-btn"
          aria-label={done ? "Reactivar nota" : "Completar nota"}
          title={done ? "Reactivar" : "Completar"}
          onClick={() => update({ status: done ? "active" : "completed" })}
        >
          {done ? <RotateCcw size={17} /> : <Check size={18} />}
        </button>
        <DeleteButton onDelete={() => run(api.deleteNote(note.id))} />
      </footer>
    </article>
  );
}
