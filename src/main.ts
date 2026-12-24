import { getCurrentWindow } from "@tauri-apps/api/window";
import { mount } from "svelte";
import App from "./App.svelte";
import { followDisplayLanguage } from "./lib/display-language.svelte";
import { SETTINGS_WINDOW } from "./lib/settings";
import SettingsWindow from "./SettingsWindow.svelte";

const target = document.getElementById("app");
if (!target) {
  throw new Error("index.html has no #app element to mount into");
}

// One page for both windows, told apart by the label Rust gave the window: the settings window then
// draws its colour scheme before the first paint with the same script in index.html's head.
const screen = getCurrentWindow().label === SETTINGS_WINDOW ? SettingsWindow : App;

void followDisplayLanguage().then(() => mount(screen, { target }));
