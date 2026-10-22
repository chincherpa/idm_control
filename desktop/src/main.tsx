import React from "react";
import ReactDOM from "react-dom/client";
import App from "./App";
import { initBridge } from "./ipc/bridge";
import { loadRegistry } from "./store/registry";
import "./theme.css";

async function boot() {
  const [dispose] = await Promise.all([initBridge(), loadRegistry()]);
  import.meta.hot?.dispose(dispose);
  ReactDOM.createRoot(document.getElementById("root") as HTMLElement).render(
    <React.StrictMode>
      <App />
    </React.StrictMode>,
  );
}

boot();
