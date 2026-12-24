import { Plus, Search, Settings2 } from "lucide-react";
import { useEffect, useState } from "react";
import { NoteCard } from "../components/NoteCard";
import { NoteEditor } from "../components/NoteEditor";
import { api } from "../lib/api";
import { run, showError } from "../lib/errors";
import { useNotes } from "../lib/hooks";
import type { Note } from "../types";
import { SettingsView } from "./SettingsView";

/** Fijadas primero, luego la fecha más próxima, luego lo último editado. */
export function sortNotes(notes: Note[]): Note[] {
  return [...notes].sort(
    (a, b) =>
      Number(b.pinned) - Number(a.pinned) ||
      (a.nextTargetAt ?? "9999-99").localeCompare(b.nextTargetAt ?? "9999-99") ||
      b.updatedAt.localeCompare(a.updatedAt),
  );
}

export function Board() {
  const notes = useNotes();
  const [status, setStatus] = useState<Note["status"]>("active");
  const [query, setQuery] = useState("");
  const [openId, setOpenId] = useState<string | null>(null);
  const [settingsOpen, setSettingsOpen] = useState(false);
  const now = new Date();

  useEffect(() => {
    api.startupWarning().then((w) => w && showError(w), showError);
  }, []);

  if (settingsOpen) return <SettingsView onBack={() => setSettingsOpen(false)} />;

  const create = async () => {
    const note = await api.createNote();
    setStatus("active");
    setQuery("");
    setOpenId(note.id);
  };

  const text = query.trim().toLocaleLowerCase("es");
  const visible = sortNotes(
    (notes ?? []).filter(
      (n) => n.status === status && `${n.title}\n${n.body}`.toLocaleLowerCase("es").includes(text),
    ),
  );
  const count = (s: Note["status"]) => notes?.filter((n) => n.status === s).length ?? 0;
  const open = notes?.find((n) => n.id === openId);

  return (
    <main className="flex h-full min-h-0 flex-1 flex-col">
      <header className="flex flex-wrap items-center gap-2 border-b border-line bg-panel px-4 py-3">
        <div role="group" aria-label="Filtrar notas" className="flex rounded-md bg-desk p-0.5">
          {(["active", "completed"] as const).map((s) => (
            <button
              key={s}
              type="button"
              aria-pressed={status === s}
              onClick={() => setStatus(s)}
              className="h-8 rounded px-3 text-sm font-semibold text-muted aria-pressed:bg-white aria-pressed:text-ink aria-pressed:shadow-sm"
            >
              {s === "active" ? "Activas" : "Completadas"} {count(s)}
            </button>
          ))}
        </div>
        <label className="relative min-w-40 flex-1">
          <Search size={16} className="pointer-events-none absolute top-1/2 left-2.5 -translate-y-1/2 text-muted" />
          <input
            type="search"
            value={query}
            onChange={(e) => setQuery(e.target.value)}
            placeholder="Buscar"
            aria-label="Buscar notas"
            className="field w-full pl-8"
          />
        </label>
        <button type="button" className="icon-btn size-9" aria-label="Configuración" title="Configuración" onClick={() => setSettingsOpen(true)}>
          <Settings2 size={19} />
        </button>
        <button type="button" className="btn bg-ink text-white hover:bg-black" onClick={() => run(create())}>
          <Plus size={18} /> Nueva nota
        </button>
      </header>

      <section aria-label="Notas" className="min-h-0 flex-1 overflow-y-auto p-4">
        {notes && visible.length === 0 ? (
          <p className="mt-24 text-center text-muted">
            {text
              ? `Ninguna nota contiene "${query.trim()}".`
              : status === "active"
                ? "No tienes notas activas. Crea una con «Nueva nota»."
                : "Aquí verás las notas que completes."}
          </p>
        ) : (
          <div className="grid grid-cols-[repeat(auto-fill,minmax(230px,1fr))] gap-4">
            {visible.map((note) => (
              <NoteCard key={note.id} note={note} now={now} onOpen={() => setOpenId(note.id)} />
            ))}
          </div>
        )}
      </section>

      {open && <NoteEditor key={open.id} note={open} now={now} onClose={() => setOpenId(null)} />}
    </main>
  );
}
