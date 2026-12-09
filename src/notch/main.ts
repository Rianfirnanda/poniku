import { mount } from "svelte";
import { invoke } from "@tauri-apps/api/core";
import "../app.css";
import "./notch.css";
import Notch from "./Notch.svelte";

document.addEventListener("contextmenu", (e) => {
  if (!(e.target instanceof HTMLInputElement || e.target instanceof HTMLTextAreaElement)) e.preventDefault();
});

export default mount(Notch, { target: document.getElementById("app")! });

window.addEventListener("error", (e) => {
  invoke("log_js", { message: `${e.message} @ ${e.filename}:${e.lineno}` }).catch(() => {});
});
window.addEventListener("unhandledrejection", (e) => {
  invoke("log_js", { message: `promise: ${String(e.reason)}` }).catch(() => {});
});
