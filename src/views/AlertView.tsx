import { BellRing, Check } from "lucide-react";
import { useEffect, useState } from "react";
import { api } from "../lib/api";
import { showError } from "../lib/errors";
import { useNote } from "../lib/hooks";
import { chime } from "../lib/sound";
import { countdown, describeRepeat, formatDate } from "../lib/time";

/** Recordatorio. Ningún botón recibe el foco al abrir: si estabas tecleando, un Enter no lo cierra. */
export function AlertView({ id }: { id: string }) {
  const note = useNote(id);
  const [canSnooze, setCanSnooze] = useState(true);
  const [busy, setBusy] = useState(false);

  useEffect(() => {
    api
      .getSettings()
      .then((s) => {
        setCanSnooze(s.snoozeEnabled);
        if (s.sound) return chime();
      })
      .catch(showError);
  }, []);

  if (!note) return null;
  const now = new Date();
  const target = note.due?.target ?? note.nextTargetAt;
  const repeats = note.due && note.due.reminder.kind !== "once" ? note.due.reminder : null;
  // La alerta responde al recordatorio que muestra, no a los demás de la nota.
  const reminderId = note.due?.reminder.id ?? note.reminders[0]?.id ?? "";
  const heading = repeats ? describeRepeat(repeats) : target ? countdown(target, now) : "Recordatorio";

  const answer = (action: () => Promise<unknown>) => {
    setBusy(true);
    action().catch((e) => {
      setBusy(false);
      showError(e);
    });
  };
  const outline = "btn border border-current/45 hover:bg-black/10 disabled:opacity-60";

  return (
    <main
      role="alertdialog"
      aria-labelledby="alert-title"
      aria-describedby="alert-body"
      data-color={note.color}
      className="flex min-h-0 flex-1 flex-col"
    >
      <header data-tauri-drag-region className="strip shrink-0 px-6 py-4">
        <div className="alert-enter pointer-events-none flex items-center gap-3">
          <BellRing size={28} aria-hidden />
          <div>
            <p className="text-2xl leading-tight font-bold">{heading}</p>
            {target && <p className="text-sm">{formatDate(target, now)}</p>}
          </div>
        </div>
      </header>
      <section className="min-h-0 flex-1 overflow-y-auto px-6 py-4 select-text">
        <h1 id="alert-title" className={note.title ? "text-xl font-bold break-words" : "sr-only"}>
          {note.title || "Recordatorio"}
        </h1>
        <p id="alert-body" className="mt-1 text-base leading-relaxed break-words whitespace-pre-wrap">
          {note.body}
        </p>
      </section>
      <footer className="shrink-0 space-y-2 px-6 pt-2 pb-5">
        <div className="grid grid-flow-col auto-cols-fr gap-2">
          {canSnooze && (
            <>
              <button type="button" disabled={busy} className={outline} onClick={() => answer(() => api.snooze(id, reminderId, 15))}>
                Posponer 15 min
              </button>
              <button type="button" disabled={busy} className={outline} onClick={() => answer(() => api.snooze(id, reminderId, 60))}>
                Posponer 1 hora
              </button>
            </>
          )}
          {/* Completar apaga todos los recordatorios: si hay más, eso se decide en el panel. */}
          {note.reminders.length === 1 && note.reminders[0].kind === "once" && (
            <button
              type="button"
              disabled={busy}
              className={outline}
              onClick={() => answer(() => api.updateNote(id, { status: "completed" }))}
            >
              <Check size={16} /> Completar
            </button>
          )}
        </div>
        <button
          type="button"
          disabled={busy}
          onClick={() => answer(() => api.dismiss(id, reminderId))}
          className="btn h-11 w-full bg-(--note-ink) text-base text-(--paper) hover:opacity-90 disabled:opacity-60"
        >
          Entendido
        </button>
      </footer>
    </main>
  );
}
