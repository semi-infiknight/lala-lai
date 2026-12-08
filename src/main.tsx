import React from "react";
import ReactDOM from "react-dom/client";
import App from "./App";
import { PreferencesStandalone } from "./components/Preferences/PreferencesStandalone";
import { FloatTimerWindow } from "./windows/FloatTimer";
import { CueListWindow } from "./windows/CueListWindow";
import { StageMonitorWindow } from "./windows/StageMonitorWindow";
import { MixerWindow } from "./windows/MixerWindow";

// Synchronously read window label from Tauri internals — no function call,
// no async, no crash if the object isn't present (e.g. pure browser dev).
interface TauriInternals {
  metadata?: { currentWindow?: { label?: string } };
}
const tauriLabel: string | undefined =
  (window as unknown as { __TAURI_INTERNALS__?: TauriInternals }).__TAURI_INTERNALS__?.metadata?.currentWindow?.label;

const root = ReactDOM.createRoot(document.getElementById("root") as HTMLElement);
root.render(
  <React.StrictMode>
    {tauriLabel?.startsWith("cart-") ? (
      <CueListWindow kind="cart" />
    ) : tauriLabel?.startsWith("cue-list-") ? (
      <CueListWindow kind="sequential" />
    ) : tauriLabel?.startsWith("stage-monitor-") ? (
      <StageMonitorWindow />
    ) : tauriLabel === "preferences" ? (
      <PreferencesStandalone />
    ) : tauriLabel === "float-timer" ? (
      <FloatTimerWindow />
    ) : tauriLabel === "mixer" ? (
      <MixerWindow />
    ) : (
      <App />
    )}
  </React.StrictMode>
);

// First paint done — fade the loading splash out and remove it.
requestAnimationFrame(() => {
  const splash = document.getElementById("splash");
  if (!splash) return;
  splash.classList.add("splash-hide");
  setTimeout(() => splash.remove(), 300);
});
