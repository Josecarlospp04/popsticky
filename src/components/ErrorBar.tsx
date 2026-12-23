import { X } from "lucide-react";
import { clearError, useError } from "../lib/errors";

export function ErrorBar() {
  const error = useError();
  if (!error) return null;
  return (
    <div role="alert" className="flex items-start gap-2 bg-danger px-3 py-2 text-sm text-white">
      <p className="min-w-0 flex-1 break-words select-text">{error}</p>
      <button type="button" aria-label="Cerrar aviso" onClick={clearError}>
        <X size={18} />
      </button>
    </div>
  );
}
