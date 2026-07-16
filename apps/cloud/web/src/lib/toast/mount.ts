import { createElement } from "react";
import { createRoot, type Root } from "react-dom/client";
import ToastViewport from "@/components/feedback/Toast";
import { toast, toastStore } from "@/lib/toast/store";

/**
 * Mounts the **one** toast viewport for the document into the persisted `popover`
 * host. Idempotent: the host carries `transition:persist` so it (and this React
 * root) survive Astro soft navigations, and the `data-mounted` guard means repeated
 * boots — initial load and every `astro:after-swap` — never double-mount. The store
 * is a module singleton, so toasts raised on one page stay alive across navigations.
 */
let root: Root | null = null;

export function mountToasts(): void {
  const el = document.getElementById("lh-toast-root");
  if (!el || el.dataset.mounted) return;
  el.dataset.mounted = "1";
  root = createRoot(el);
  root.render(createElement(ToastViewport));

  // Replay any confirmation queued before a redirect (delete + navigate). The
  // viewport's first snapshot read picks these up regardless of emit timing.
  toastStore.drainFlash();

  // Dev affordance: preview toasts from the console, e.g. `__toast.error("oops")`
  // or `__toast.success("Saved")`.
  if (typeof window !== "undefined") {
    (window as unknown as { __toast: typeof toast }).__toast = toast;
  }
}
