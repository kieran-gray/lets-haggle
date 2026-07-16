/**
 * The app's single toast store. Like the QueryClient and realtime client, it is a
 * **module singleton** with a framework-agnostic surface, so any caller can raise a
 * toast: React islands (each its own `createRoot`), vanilla client scripts (upload
 * dialog, new-workspace form), and Astro page scripts all import `toast` and hit the
 * same queue. A single `ToastViewport` (mounted once per document) subscribes via
 * `useSyncExternalStore` and renders the stack.
 *
 * Dismissal is two-phase so the viewport can play an exit: `dismiss` flips `open` to
 * false (the item animates out), then the item calls `remove` once the transition
 * ends.
 */

export type ToastVariant = "success" | "error" | "warning" | "info";

export interface ToastAction {
  label: string;
  onClick: () => void;
}

export interface ToastOptions {
  /** Optional heading shown above the message in a stronger weight. */
  title?: string;
  /** Auto-dismiss delay in ms. `0` keeps it until dismissed. Defaults per variant. */
  duration?: number;
  /** A single inline affordance, e.g. a "Retry" of the failed action. */
  action?: ToastAction;
  /**
   * Coalescing key. Raising another toast with the same key updates the existing
   * one in place instead of stacking a duplicate — e.g. a save that fails twice
   * shows one toast, not two.
   */
  key?: string;
}

export interface Toast extends ToastOptions {
  id: string;
  variant: ToastVariant;
  message: string;
  /** Goes false on dismiss; the item lingers briefly so its exit can play. */
  open: boolean;
}

// Errors linger longest (they may need action); confirmations clear quickly.
const DEFAULT_DURATION: Record<ToastVariant, number> = {
  success: 4000,
  info: 5000,
  warning: 6000,
  error: 8000,
};

// Beyond this, the oldest open toast is retired so the stack never towers.
const MAX_VISIBLE = 4;

let toasts: Toast[] = [];
let counter = 0;
const listeners = new Set<() => void>();

function emit(): void {
  for (const listener of listeners) listener();
}

function subscribe(listener: () => void): () => void {
  listeners.add(listener);
  return () => {
    listeners.delete(listener);
  };
}

// Returns the same reference between mutations so useSyncExternalStore stays stable.
function getSnapshot(): Toast[] {
  return toasts;
}

const EMPTY: Toast[] = [];
function getServerSnapshot(): Toast[] {
  return EMPTY;
}

function dismiss(id: string): void {
  let changed = false;
  toasts = toasts.map((t) => {
    if (t.id === id && t.open) {
      changed = true;
      return { ...t, open: false };
    }
    return t;
  });
  if (changed) emit();
}

function remove(id: string): void {
  const next = toasts.filter((t) => t.id !== id);
  if (next.length !== toasts.length) {
    toasts = next;
    emit();
  }
}

function show(
  variant: ToastVariant,
  message: string,
  opts: ToastOptions = {},
): string {
  const duration = opts.duration ?? DEFAULT_DURATION[variant];

  if (opts.key) {
    const existing = toasts.find((t) => t.key === opts.key && t.open);
    if (existing) {
      toasts = toasts.map((t) =>
        t.id === existing.id
          ? {
              ...t,
              variant,
              message,
              duration,
              title: opts.title,
              action: opts.action,
            }
          : t,
      );
      emit();
      return existing.id;
    }
  }

  const id = `t${++counter}`;
  toasts = [
    ...toasts,
    {
      id,
      variant,
      message,
      open: true,
      duration,
      title: opts.title,
      action: opts.action,
      key: opts.key,
    },
  ];

  const open = toasts.filter((t) => t.open);
  if (open.length > MAX_VISIBLE) {
    const overflow = open.slice(0, open.length - MAX_VISIBLE);
    toasts = toasts.map((t) =>
      overflow.includes(t) ? { ...t, open: false } : t,
    );
  }

  emit();
  return id;
}

function clear(): void {
  if (!toasts.some((t) => t.open)) return;
  toasts = toasts.map((t) => ({ ...t, open: false }));
  emit();
}

// "Flash" toasts survive a full navigation: a destructive action that redirects
// (e.g. delete -> window.location.href) would otherwise tear down this in-memory
// store before the confirmation paints. We stash it in sessionStorage and replay it
// once the next document mounts the viewport. Actions can't be serialised, so flash
// toasts are confirmations only.
const FLASH_KEY = "lh-toast-flash";

type FlashToast = {
  variant: ToastVariant;
  message: string;
  title?: string;
  duration?: number;
};

function flash(
  variant: ToastVariant,
  message: string,
  opts: Pick<ToastOptions, "title" | "duration"> = {},
): void {
  if (typeof sessionStorage === "undefined") return;
  try {
    const queue: FlashToast[] = JSON.parse(
      sessionStorage.getItem(FLASH_KEY) ?? "[]",
    );
    queue.push({
      variant,
      message,
      title: opts.title,
      duration: opts.duration,
    });
    sessionStorage.setItem(FLASH_KEY, JSON.stringify(queue));
  } catch {
    // Storage unavailable (private mode / quota) — drop the confirmation.
  }
}

function drainFlash(): void {
  if (typeof sessionStorage === "undefined") return;
  try {
    const raw = sessionStorage.getItem(FLASH_KEY);
    if (!raw) return;
    sessionStorage.removeItem(FLASH_KEY);
    const queue = JSON.parse(raw) as FlashToast[];
    for (const f of queue)
      show(f.variant, f.message, { title: f.title, duration: f.duration });
  } catch {
    // Ignore malformed payloads.
  }
}

/** Subscription surface for the viewport. Not for feature code — use `toast`. */
export const toastStore = {
  subscribe,
  getSnapshot,
  getServerSnapshot,
  dismiss,
  remove,
  drainFlash,
};

/**
 * Raise a toast from anywhere. `toast.error(...)` / `toast.success(...)` cover the
 * common cases; pass `{ title, action, duration, key }` for more.
 *
 *   toast.error("Couldn't save changes.");
 *   toast.success("Workspace deleted.");
 *   toast.error("Re-index failed.", { action: { label: "Retry", onClick: retry } });
 */
export const toast = {
  show,
  success: (message: string, opts?: ToastOptions) =>
    show("success", message, opts),
  error: (message: string, opts?: ToastOptions) => show("error", message, opts),
  warning: (message: string, opts?: ToastOptions) =>
    show("warning", message, opts),
  info: (message: string, opts?: ToastOptions) => show("info", message, opts),
  /** Queue a confirmation to appear after a full navigation (e.g. delete + redirect). */
  flash,
  dismiss,
  clear,
};
