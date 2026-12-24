import { CalendarDays, CalendarSync, Repeat, X } from "lucide-react";
import type { ReactNode } from "react";
import { DAY_NAMES, inDays } from "../lib/time";
import type { Reminder, Rule } from "../types";
import { DateInput } from "./DateInput";
import { TimeInput } from "./TimeInput";

/** Solo debe ser único dentro de la nota. */
const newId = () => `${Date.now().toString(36)}-${Math.random().toString(36).slice(2, 8)}`;

interface Props {
  value: Reminder[];
  onChange: (reminders: Reminder[]) => void;
}

export function ReminderList({ value, onChange }: Props) {
  const add = (rule: Rule) => onChange([...value, { ...rule, id: newId() }]);
  const today = new Date();

  return (
    <div className="space-y-2 text-sm">
      {value.length > 0 && (
        <ul aria-label="Recordatorios" className="-mx-1 max-h-44 space-y-2 overflow-y-auto p-1">
          {value.map((reminder, i) => (
            <li key={reminder.id} className="flex items-start gap-1">
              <div className="flex min-h-9 min-w-0 flex-1 flex-wrap items-center gap-2">
                <Fields value={reminder} onChange={(next) => onChange(value.map((r) => (r.id === reminder.id ? next : r)))} />
              </div>
              <button
                type="button"
                className="icon-btn mt-0.5"
                aria-label={`Quitar recordatorio ${i + 1}`}
                title="Quitar"
                onClick={() => onChange(value.filter((r) => r.id !== reminder.id))}
              >
                <X size={17} />
              </button>
            </li>
          ))}
        </ul>
      )}
      <div role="group" aria-label="Agregar recordatorio" className="flex flex-wrap items-center gap-2">
        <span className="font-semibold">Recordar</span>
        <AddButton icon={<CalendarDays size={16} />} label="Fecha" onClick={() => add({ kind: "once", at: inDays(1, 9, today) })} />
        <AddButton
          icon={<Repeat size={16} />}
          label="Cada semana"
          onClick={() => add({ kind: "weekly", weekdays: [today.getDay() || 7], time: "09:00" })}
        />
        <AddButton icon={<CalendarSync size={16} />} label="Cada mes" onClick={() => add({ kind: "monthly", day: 1, time: "09:00" })} />
      </div>
    </div>
  );
}

function AddButton({ icon, label, onClick }: { icon: ReactNode; label: string; onClick: () => void }) {
  return (
    <button
      type="button"
      onClick={onClick}
      className="flex h-9 items-center gap-1.5 rounded-md border border-current/35 px-2.5 hover:bg-black/10"
    >
      {icon} {label}
    </button>
  );
}

function Fields({ value, onChange }: { value: Reminder; onChange: (reminder: Reminder) => void }) {
  switch (value.kind) {
    case "once":
      return <DateInput value={value.at} onChange={(at) => onChange({ ...value, at })} />;
    case "weekly": {
      const toggle = (day: number) => {
        const weekdays = value.weekdays.includes(day)
          ? value.weekdays.filter((d) => d !== day)
          : [...value.weekdays, day].sort();
        // Sin ningún día no habría recordatorio: para eso está el botón de quitar.
        if (weekdays.length > 0) onChange({ ...value, weekdays });
      };
      return (
        <>
          Cada
          <div role="group" aria-label="Días de la semana" className="flex gap-1">
            {DAY_NAMES.map((name, i) => (
              <button
                key={name}
                type="button"
                aria-label={name}
                title={name}
                aria-pressed={value.weekdays.includes(i + 1)}
                onClick={() => toggle(i + 1)}
                className="size-8 rounded-full border border-current/35 font-semibold aria-pressed:bg-(--note-ink) aria-pressed:text-(--paper)"
              >
                {"LMXJVSD"[i]}
              </button>
            ))}
          </div>
          a las
          <TimeInput label="Hora" value={value.time} onChange={(time) => onChange({ ...value, time })} />
        </>
      );
    }
    case "monthly":
      return (
        <>
          El día
          <select
            aria-label="Día del mes"
            value={value.day}
            onChange={(e) => onChange({ ...value, day: Number(e.target.value) })}
            className="field"
          >
            {Array.from({ length: 31 }, (_, i) => (
              <option key={i} value={i + 1}>
                {i + 1}
              </option>
            ))}
          </select>
          de cada mes a las
          <TimeInput label="Hora" value={value.time} onChange={(time) => onChange({ ...value, time })} />
          {value.day > 28 && <span className="text-xs opacity-80">En meses más cortos, el último día.</span>}
        </>
      );
  }
}
