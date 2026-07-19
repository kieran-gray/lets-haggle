interface PageState {
  overflow: string;
  bodyPosition: string;
  bodyTop: string;
  bodyWidth: string;
  scrollY: number;
}

let pageState: PageState | null = null;
let pageLockCount = 0;

export function lockPage(): () => void {
  if (pageLockCount === 0) {
    pageState = {
      overflow: document.documentElement.style.overflow,
      bodyPosition: document.body.style.position,
      bodyTop: document.body.style.top,
      bodyWidth: document.body.style.width,
      scrollY: window.scrollY,
    };
    document.documentElement.style.overflow = "hidden";
    document.body.style.position = "fixed";
    document.body.style.top = `-${pageState.scrollY}px`;
    document.body.style.width = "100%";
  }
  pageLockCount += 1;
  let released = false;
  return () => {
    if (released) return;
    released = true;
    pageLockCount = Math.max(0, pageLockCount - 1);
    if (pageLockCount !== 0 || !pageState) return;
    document.documentElement.style.overflow = pageState.overflow;
    document.body.style.position = pageState.bodyPosition;
    document.body.style.top = pageState.bodyTop;
    document.body.style.width = pageState.bodyWidth;
    window.scrollTo(0, pageState.scrollY);
    pageState = null;
  };
}

function focusableElements(panel: HTMLElement): HTMLElement[] {
  return [
    ...panel.querySelectorAll<HTMLElement>(
      'button:not(:disabled),a[href],input:not(:disabled),select:not(:disabled),textarea:not(:disabled),[tabindex]:not([tabindex="-1"])',
    ),
  ].filter(
    (node) =>
      !node.hidden &&
      !node.closest("[hidden]") &&
      getComputedStyle(node).display !== "none" &&
      getComputedStyle(node).visibility !== "hidden",
  );
}

export function trapFocus(panel: HTMLElement, event: KeyboardEvent): void {
  if (event.key !== "Tab") return;
  const focusable = focusableElements(panel);
  if (focusable.length === 0) return;
  const first = focusable[0];
  const last = focusable[focusable.length - 1];
  if (event.shiftKey && document.activeElement === first) {
    event.preventDefault();
    last.focus();
  } else if (!event.shiftKey && document.activeElement === last) {
    event.preventDefault();
    first.focus();
  }
}
