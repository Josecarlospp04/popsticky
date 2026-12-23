import { ArrowLeft, Plus, X } from "lucide-react";
import { type ReactNode, useEffect, useRef, useState } from "react";
import { api } from "../lib/api";
import { showError } from "../lib/errors";
import type { Settings } from "../types";

const SUGGESTED = ["09:00", "16:00", "12:00", "19:00", "07:00", "21:00"];
const dayLabel = (d: number) => (d === 0 ? "El mismo día" : d === 1 ? "1 día antes" : `${d} días antes`);

/** Cambia cuántas horas hay, conservando las que el usuario ya eligió. */
export function resizeTimes(times: string[], count: number): string[] {
  const extra = SUGGESTED.filter((t) => !times.includes(t));
  return [...times, ...extra].slice(0, count);
}

export function SettingsView({ onBack }: { onBack: () => void }) {
  const [settings, setSettings] = useState<Settings | null>(null);
  const [problem, setProblem] = useState<string | null>(null);
  const [newDay, setNewDay] = useState("");
  // Los guardados van en fila para que el último cambio sea el que quede.
  const queue = useRef(Promise.resolve());
  // Lo último que Rust aceptó. Un cambio rechazado se revierte y no arrastra a los siguientes.
  const confirmed = useRef<Settings>(null);

  useEffect(() => {
    api.getSettings().then((s) => {
      confirmed.current = s;
      setSettings(s);
    }, showError);
  }, []);

  if (!settings) return <Shell onBack={onBack} />;

  const update = (patch: Partial<Settings>) => {
    setSettings((s) => s && { ...s, ...patch });
    queue.current = queue.current.then(async () => {
      if (!confirmed.current) return;
      const next = { ...confirmed.current, ...patch };
      try {
        await api.saveSettings(next);
        confirmed.current = next;
        setProblem(null);
      } catch (e) {
        setProblem(String(e));
        setSettings(confirmed.current);
      }
    });
  };

  const addDay = () => {
    const day = Number(newDay);
    if (newDay === "" || !Number.isInteger(day) || day < 0 || day > 365) return;
    setNewDay("");
    if (!settings.daysBefore.includes(day)) {
      update({ daysBefore: [...settings.daysBefore, day].sort((a, b) => b - a) });
    }
  };

  const fixed = settings.scheduleMode === "fixed";
  const repeated = fixed && new Set(settings.times).size < settings.times.length;
  const silent = settings.daysBefore.length === 0 && !settings.notifyAtTarget;

  return (
    <Shell onBack={onBack}>
      {(problem || silent || repeated) && (
        <p role="alert" className="sticky top-0 z-10 bg-panel py-4 text-sm font-semibold text-danger">
          {problem
            ? `No se guardó: ${problem}`
            : silent
              ? "Con estas reglas no saldrá ningún aviso. Agrega un día o activa el aviso a la hora exacta."
              : "Hay horas repetidas: solo contarán una vez."}
        </p>
      )}

      <Section title="Qué días avisar">
        <ul className="flex flex-wrap gap-2">
          {settings.daysBefore.map((day) => (
            <li
              key={day}
              className="flex h-9 items-center rounded-md border border-line bg-white pl-3 text-sm font-semibold"
            >
              {dayLabel(day)}
              <button
                type="button"
                className="icon-btn"
                aria-label={`Quitar ${dayLabel(day)}`}
                onClick={() => update({ daysBefore: settings.daysBefore.filter((d) => d !== day) })}
              >
                <X size={15} />
              </button>
            </li>
          ))}
        </ul>
        <form
          className="mt-3 flex items-center gap-2 text-sm"
          onSubmit={(e) => {
            e.preventDefault();
            addDay();
          }}
        >
          <input
            type="number"
            min={0}
            max={365}
            value={newDay}
            onChange={(e) => setNewDay(e.target.value)}
            aria-label="Días de anticipación"
            placeholder="7"
            className="field w-20"
          />
          días antes
          <button
            type="submit"
            disabled={newDay === ""}
            className="btn border border-line bg-white disabled:opacity-50"
          >
            <Plus size={16} /> Agregar
          </button>
        </form>
      </Section>

      <Section title="Cuántas veces al día">
        <div className="space-y-4 text-sm">
          <Radio checked={fixed} onSelect={() => update({ scheduleMode: "fixed" })} label="A horas concretas">
            <div className="flex flex-wrap items-center gap-2">
              <select
                aria-label="Repeticiones por día"
                value={settings.times.length}
                onChange={(e) => update({ times: resizeTimes(settings.times, Number(e.target.value)) })}
                className="field"
              >
                {SUGGESTED.map((_, i) => (
                  <option key={i} value={i + 1}>
                    {i === 0 ? "1 vez" : `${i + 1} veces`}
                  </option>
                ))}
              </select>
              {settings.times.map((time, i) => (
                <TimeInput
                  key={i}
                  label={`Hora ${i + 1}`}
                  value={time}
                  onChange={(t) => update({ times: settings.times.map((old, j) => (j === i ? t : old)) })}
                />
              ))}
            </div>
          </Radio>
          <Radio
            checked={!fixed}
            onSelect={() => update({ scheduleMode: "interval" })}
            label="Cada cierto tiempo"
          >
            <div className="flex flex-wrap items-center gap-2">
              Cada
              <select
                aria-label="Intervalo en horas"
                value={settings.intervalHours}
                onChange={(e) => update({ intervalHours: Number(e.target.value) })}
                className="field"
              >
                {Array.from({ length: 12 }, (_, i) => (
                  <option key={i} value={i + 1}>
                    {i === 0 ? "1 hora" : `${i + 1} horas`}
                  </option>
                ))}
              </select>
              de
              <TimeInput
                label="Desde"
                value={settings.windowStart}
                onChange={(windowStart) => update({ windowStart })}
              />
              a
              <TimeInput
                label="Hasta"
                value={settings.windowEnd}
                onChange={(windowEnd) => update({ windowEnd })}
              />
            </div>
          </Radio>
          <Toggle
            label="Avisar también a la hora exacta de la nota"
            checked={settings.notifyAtTarget}
            onChange={(notifyAtTarget) => update({ notifyAtTarget })}
          />
        </div>
      </Section>

      <Section title="Ventana de aviso">
        <div className="space-y-3 text-sm">
          <Toggle
            label="Reproducir un sonido suave"
            checked={settings.sound}
            onChange={(sound) => update({ sound })}
          />
          <Toggle
            label="Permitir posponer 15 min o 1 hora"
            checked={settings.snoozeEnabled}
            onChange={(snoozeEnabled) => update({ snoozeEnabled })}
          />
        </div>
      </Section>

      <Section title="Inicio">
        <div className="text-sm">
          <Toggle
            label="Abrir PopSticky al iniciar sesión"
            hint="Los avisos solo salen mientras PopSticky está abierta, aunque sea en la bandeja."
            checked={settings.autostart}
            onChange={(autostart) => update({ autostart })}
          />
        </div>
      </Section>
    </Shell>
  );
}

function Shell({ onBack, children }: { onBack: () => void; children?: ReactNode }) {
  return (
    <main className="flex h-full min-h-0 flex-1 flex-col">
      <header className="flex items-center gap-2 border-b border-line bg-panel px-4 py-3">
        <button
          type="button"
          className="icon-btn size-9"
          aria-label="Volver a las notas"
          title="Volver"
          onClick={onBack}
        >
          <ArrowLeft size={20} />
        </button>
        <h1 className="text-lg font-bold">Configuración</h1>
      </header>
      <div className="min-h-0 flex-1 overflow-y-auto bg-panel">
        <div className="mx-auto max-w-2xl divide-y divide-line px-6 pb-10">{children}</div>
      </div>
    </main>
  );
}

function Section({ title, children }: { title: string; children: ReactNode }) {
  return (
    <section className="py-6">
      <h2 className="mb-3 font-bold">{title}</h2>
      {children}
    </section>
  );
}

interface RadioProps {
  label: string;
  checked: boolean;
  onSelect: () => void;
  children: ReactNode;
}

function Radio({ label, checked, onSelect, children }: RadioProps) {
  return (
    <div>
      <label className="flex items-center gap-2.5 font-semibold">
        <input
          type="radio"
          name="schedule"
          checked={checked}
          onChange={onSelect}
          className="size-4 accent-ink"
        />
        {label}
      </label>
      {checked && <div className="mt-2 pl-6.5">{children}</div>}
    </div>
  );
}

interface ToggleProps {
  label: string;
  hint?: string;
  checked: boolean;
  onChange: (checked: boolean) => void;
}

function Toggle({ label, hint, checked, onChange }: ToggleProps) {
  return (
    <label className="flex items-start gap-2.5">
      <input
        type="checkbox"
        checked={checked}
        onChange={(e) => onChange(e.target.checked)}
        className="mt-0.5 size-4 accent-ink"
      />
      <span>
        {label}
        {hint && <span className="mt-0.5 block text-muted">{hint}</span>}
      </span>
    </label>
  );
}

interface TimeInputProps {
  label: string;
  value: string;
  onChange: (value: string) => void;
}

/** Guarda al salir del campo: mientras se teclea, la hora pasa por valores a medias. */
function TimeInput({ label, value, onChange }: TimeInputProps) {
  const [draft, setDraft] = useState(value);
  useEffect(() => setDraft(value), [value]);
  return (
    <input
      type="time"
      aria-label={label}
      value={draft}
      onChange={(e) => setDraft(e.target.value)}
      onBlur={() => {
        if (!draft) setDraft(value);
        else if (draft !== value) onChange(draft);
      }}
      className="field"
    />
  );
}
