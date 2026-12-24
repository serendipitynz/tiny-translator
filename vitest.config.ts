import { svelte } from "@sveltejs/vite-plugin-svelte";
import { defineConfig } from "vitest/config";

// Kept apart from vite.config.ts, which is tuned for `tauri dev` (fixed port, Rust-side watch
// exclusions). The Svelte plugin is here for `$state` in `.svelte.ts` modules.
export default defineConfig({
  plugins: [svelte()],
  test: {
    include: ["src/**/*.test.ts"],
    environment: "node",
  },
});
