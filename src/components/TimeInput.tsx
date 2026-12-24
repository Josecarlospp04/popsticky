import { useEffect, useState } from "react";

interface TimeInputProps {
  label: string;
  value: string;
  onChange: (value: string) => void;
}

/** Guarda al salir del campo: mientras se teclea, la hora pasa por valores a medias. */
export function TimeInput({ label, value, onChange }: TimeInputProps) {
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
