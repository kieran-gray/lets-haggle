import {
  useCallback,
  useEffect,
  useRef,
  useSyncExternalStore,
  type TransitionEvent,
} from "react";
import Icon from "@/components/Icon";
import type { IconName } from "@/lib/icons";
import { toastStore, type Toast, type ToastVariant } from "@/lib/toast/store";

/**
 * Variant treatment. Colour lands in exactly two places — the left accent edge and
 * the glyph — while the body text stays neutral, so a toast reads as quiet structure
 * carrying one meaningful colour (per the design system).
 */
const VARIANT: Record<
  ToastVariant,
  { icon: IconName; edge: string; glyph: string; alert: boolean }
> = {
  success: {
    icon: "circle-check",
    edge: "border-l-success",
    glyph: "text-success",
    alert: false,
  },
  error: {
    icon: "circle-x",
    edge: "border-l-error",
    glyph: "text-error",
    alert: true,
  },
  warning: {
    icon: "warning",
    edge: "border-l-warning",
    glyph: "text-warning",
    alert: true,
  },
  info: {
    icon: "info",
    edge: "border-l-info",
    glyph: "text-info",
    alert: false,
  },
};

function ToastItem({ toast }: { toast: Toast }) {
  const v = VARIANT[toast.variant];
  const timer = useRef<ReturnType<typeof setTimeout> | undefined>(undefined);

  const clearTimer = useCallback(() => {
    if (timer.current) {
      clearTimeout(timer.current);
      timer.current = undefined;
    }
  }, []);

  const startTimer = useCallback(() => {
    clearTimer();
    if (!toast.open || !toast.duration) return;
    timer.current = setTimeout(
      () => toastStore.dismiss(toast.id),
      toast.duration,
    );
  }, [clearTimer, toast.open, toast.duration, toast.id]);

  useEffect(() => {
    startTimer();
    return clearTimer;
  }, [startTimer, clearTimer]);

  // Phase two of dismissal: drop the item once its collapse transition ends. A
  // fallback timeout covers reduced motion (no transition fires) and any missed
  // event, so a dismissed toast is never stranded in the store.
  useEffect(() => {
    if (toast.open) return;
    const fallback = setTimeout(() => toastStore.remove(toast.id), 280);
    return () => clearTimeout(fallback);
  }, [toast.open, toast.id]);

  const onTransitionEnd = (e: TransitionEvent) => {
    if (
      e.target === e.currentTarget &&
      !toast.open &&
      e.propertyName === "grid-template-rows"
    )
      toastStore.remove(toast.id);
  };

  return (
    <div
      className="lh-toast-row pointer-events-auto w-full sm:w-80"
      data-closing={toast.open ? undefined : ""}
      onTransitionEnd={onTransitionEnd}
    >
      <div className="min-h-0">
        <div
          className={`lh-toast bg-base-100/90 border-base-300 ${v.edge} rounded-box flex items-start gap-2.5 border border-l-2 py-3 pr-2.5 pl-3.5 backdrop-blur-md`}
          data-state={toast.open ? "open" : "closed"}
          role={v.alert ? "alert" : "status"}
          onMouseEnter={clearTimer}
          onFocusCapture={clearTimer}
          onMouseLeave={startTimer}
          onBlurCapture={startTimer}
        >
          <Icon name={v.icon} className={`${v.glyph} mt-px size-5 shrink-0`} />
          <div className="min-w-0 flex-1 pt-px">
            {toast.title && (
              <p className="text-sm leading-snug font-medium">{toast.title}</p>
            )}
            <p
              className={`text-sm leading-snug break-words ${
                toast.title
                  ? "text-base-content/65 mt-0.5"
                  : "text-base-content/90"
              }`}
            >
              {toast.message}
            </p>
            {toast.action && (
              <button
                type="button"
                className="text-primary hover:text-primary/80 mt-2 text-xs font-medium underline-offset-2 hover:underline"
                onClick={() => {
                  toast.action?.onClick();
                  toastStore.dismiss(toast.id);
                }}
              >
                {toast.action.label}
              </button>
            )}
          </div>
          <button
            type="button"
            aria-label="Dismiss notification"
            className="text-base-content/35 hover:text-base-content/75 -mt-0.5 shrink-0 rounded-sm p-0.5 transition-colors"
            onClick={() => toastStore.dismiss(toast.id)}
          >
            <Icon name="x" className="size-4" />
          </button>
        </div>
      </div>
    </div>
  );
}

/**
 * The one toast stack for the document. Mounted once (see `lib/toast/mount.ts`) into
 * a `popover` host so it floats above native `<dialog>` modals, which live in the
 * top layer and would otherwise paint over a fixed-position stack.
 */
export default function ToastViewport() {
  const toasts = useSyncExternalStore(
    toastStore.subscribe,
    toastStore.getSnapshot,
    toastStore.getServerSnapshot,
  );

  // Drive the popover host: open it while there are toasts, close it when empty, and
  // re-promote it above any modal opened on top of an already-visible stack.
  const prevCount = useRef(0);
  useEffect(() => {
    const host = document.getElementById("lh-toast-root");
    if (!host || typeof host.showPopover !== "function") return;
    const isOpen = host.matches(":popover-open");
    try {
      if (toasts.length > 0 && !isOpen) host.showPopover();
      else if (toasts.length === 0 && isOpen) host.hidePopover();
      else if (
        toasts.length > prevCount.current &&
        isOpen &&
        document.querySelector("dialog[open]")
      ) {
        host.hidePopover();
        host.showPopover();
      }
    } catch {
      // Popover state races (e.g. mid view-transition) are non-fatal.
    }
    prevCount.current = toasts.length;
  }, [toasts]);

  if (!toasts.length) return null;

  return (
    <div className="flex flex-col items-center gap-2 p-4 sm:items-end">
      {toasts.map((toast) => (
        <ToastItem key={toast.id} toast={toast} />
      ))}
    </div>
  );
}
