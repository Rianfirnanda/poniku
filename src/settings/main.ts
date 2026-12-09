import { mount } from "svelte";
import { invoke } from "@tauri-apps/api/core";
import "../app.css";
import "./settings.css";
import Settings from "./Settings.svelte";

export default mount(Settings, { target: document.getElementById("app")! });

window.addEventListener("error", (e) => {
  invoke("log_js", { message: `${e.message} @ ${e.filename}:${e.lineno}` }).catch(() => {});
});
window.addEventListener("unhandledrejection", (e) => {
  invoke("log_js", { message: `promise: ${String(e.reason)}` }).catch(() => {});
});
