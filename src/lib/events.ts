import { listen } from "@tauri-apps/api/event";

/** The label tauri.conf.json gives the main window. */
export const MAIN_WINDOW = "main";

/**
 * Calls `handle` with the payload of every `event` from Rust until the returned function is called.
 * Callable from `onMount`, which cannot await: a stop that comes before `listen` resolves still stops.
 */
export function listenWhileMounted<T>(event: string, handle: (payload: T) => void): () => void {
  let stopped = false;
  let unlisten: (() => void) | null = null;
  listen<T>(event, ({ payload }) => {
    if (!stopped) {
      handle(payload);
    }
  }).then((fn) => {
    if (stopped) {
      fn();
      return;
    }
    unlisten = fn;
  });
  return () => {
    stopped = true;
    unlisten?.();
  };
}
