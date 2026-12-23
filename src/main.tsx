import { isTauri } from "@tauri-apps/api/core";
import { getCurrentWindow } from "@tauri-apps/api/window";
import { StrictMode } from "react";
import { createRoot } from "react-dom/client";
import { ErrorBar } from "./components/ErrorBar";
import "./index.css";
import { AlertView } from "./views/AlertView";
import { Board } from "./views/Board";
import { FloatView } from "./views/FloatView";

/** Rust decide qué muestra cada ventana con su etiqueta: main, float-<id> o alert-<id>. */
function View({ label }: { label: string }) {
  const [kind] = label.split("-", 1);
  const id = label.slice(kind.length + 1);
  if (kind === "float") return <FloatView id={id} />;
  if (kind === "alert") return <AlertView id={id} />;
  return <Board />;
}

async function start() {
  if (import.meta.env.DEV && !isTauri()) {
    (await import("./dev/preview")).installPreview();
  }
  const root = document.getElementById("root");
  if (!root) throw new Error("Falta #root en index.html");
  createRoot(root).render(
    <StrictMode>
      <div className="flex h-full flex-col">
        <ErrorBar />
        <View label={getCurrentWindow().label} />
      </div>
    </StrictMode>,
  );
}

void start();
