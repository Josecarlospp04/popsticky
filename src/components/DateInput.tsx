import { useEffect, useRef } from "react";

interface Props {
  value: string;
  onChange: (value: string) => void;
}

export function DateInput({ value, onChange }: Props) {
  const input = useRef<HTMLInputElement>(null);

  // No controlado: mientras se teclea, el campo pasa por valores incompletos que no hay que pisar.
  useEffect(() => {
    if (input.current && input.current.value !== value) input.current.value = value;
  }, [value]);

  return (
    <input
      ref={input}
      type="datetime-local"
      aria-label="Fecha y hora"
      defaultValue={value}
      max="9999-12-31T23:59"
      onChange={(e) => {
        const next = e.target.value;
        // Al teclear el año se pasa por 0002, 0020… y al borrar, por vacío.
        if (next && Number(next.slice(0, 4)) >= 2000) onChange(next);
      }}
      onBlur={(e) => {
        if (e.target.value !== value) e.target.value = value;
      }}
      className="field"
    />
  );
}
