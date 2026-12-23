import { X } from "lucide-react";
import { useEffect, useRef } from "react";
import { inDays } from "../lib/time";

interface Props {
  value: string | null;
  onChange: (value: string | null) => void;
}

const QUICK = [
  { label: "Mañana", days: 1 },
  { label: "En 3 días", days: 3 },
  { label: "En una semana", days: 7 },
];

export function DateField({ value, onChange }: Props) {
  const input = useRef<HTMLInputElement>(null);

  // No controlado: mientras se teclea, el campo pasa por valores incompletos que no hay que pisar.
  useEffect(() => {
    if (input.current && input.current.value !== (value ?? "")) input.current.value = value ?? "";
  }, [value]);

  return (
    <div className="flex flex-wrap items-center gap-2">
      <input
        ref={input}
        type="datetime-local"
        aria-label="Fecha y hora objetivo"
        defaultValue={value ?? ""}
        max="9999-12-31T23:59"
        onChange={(e) => {
          const next = e.target.value;
          // Al teclear el año se pasa por 0002, 0020… y al borrar, por vacío.
          if (next && Number(next.slice(0, 4)) >= 2000) onChange(next);
        }}
        onBlur={(e) => {
          if (e.target.value !== (value ?? "")) e.target.value = value ?? "";
        }}
        className="field"
      />
      {value ? (
        <button type="button" className="icon-btn" aria-label="Quitar fecha" title="Quitar fecha" onClick={() => onChange(null)}>
          <X size={17} />
        </button>
      ) : (
        QUICK.map(({ label, days }) => (
          <button
            key={days}
            type="button"
            onClick={() => onChange(inDays(days, 9, new Date()))}
            className="h-9 rounded-md border border-current/35 px-2.5 text-sm hover:bg-black/10"
          >
            {label}
          </button>
        ))
      )}
    </div>
  );
}
