import { Trash2 } from "lucide-react";
import { useEffect, useState } from "react";

/** Borrar no se puede deshacer: el primer clic pide confirmación y caduca solo. */
export function DeleteButton({ onDelete }: { onDelete: () => void }) {
  const [armed, setArmed] = useState(false);
  useEffect(() => {
    if (!armed) return;
    const timer = setTimeout(() => setArmed(false), 4000);
    return () => clearTimeout(timer);
  }, [armed]);

  if (armed) {
    return (
      <button
        type="button"
        autoFocus
        // Un doble clic o un Enter mantenido en la papelera no cuentan como confirmación.
        onClick={(e) => e.detail <= 1 && onDelete()}
        onKeyDown={(e) => e.repeat && e.preventDefault()}
        className="h-8 rounded-md bg-danger px-2.5 text-sm font-semibold text-white"
      >
        ¿Eliminar?
      </button>
    );
  }
  return (
    <button type="button" className="icon-btn" aria-label="Eliminar nota" title="Eliminar" onClick={() => setArmed(true)}>
      <Trash2 size={17} />
    </button>
  );
}
