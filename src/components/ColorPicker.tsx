import { Check } from "lucide-react";
import { COLOR_NAMES, NOTE_COLORS, type NoteColor } from "../types";

interface Props {
  value: NoteColor;
  onChange: (color: NoteColor) => void;
}

export function ColorPicker({ value, onChange }: Props) {
  return (
    <div role="group" aria-label="Color de la nota" className="flex gap-1.5">
      {NOTE_COLORS.map((color) => (
        <button
          key={color}
          type="button"
          data-color={color}
          aria-label={COLOR_NAMES[color]}
          title={COLOR_NAMES[color]}
          aria-pressed={color === value}
          onClick={() => onChange(color)}
          className="grid size-7 place-items-center rounded-full border border-black/30"
        >
          {color === value && <Check size={15} strokeWidth={3} />}
        </button>
      ))}
    </div>
  );
}
