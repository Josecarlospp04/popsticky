import { useSyncExternalStore } from "react";

let message: string | null = null;
const listeners = new Set<() => void>();

export function showError(error: unknown) {
  message = error instanceof Error ? error.message : String(error);
  listeners.forEach((l) => l());
}

export function clearError() {
  message = null;
  listeners.forEach((l) => l());
}

export function useError() {
  return useSyncExternalStore(
    (l) => {
      listeners.add(l);
      return () => listeners.delete(l);
    },
    () => message,
  );
}

/** Para acciones de un botón: el error se muestra, nunca se pierde. */
export function run(action: Promise<unknown>) {
  action.catch(showError);
}
