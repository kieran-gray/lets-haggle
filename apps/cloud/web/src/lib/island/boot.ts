import type { ComponentType } from "react";
import type { Root } from "react-dom/client";
import { mountIsland, mountPlain } from "@/lib/query/island";

/**
 * Generic island runtime. `<Island name="LivePipelines" props={…} />` renders a
 * placeholder carrying `data-island` + a single `data-props` JSON blob; this boot
 * finds every un-mounted placeholder, lazy-loads the named component (each is its
 * own code-split chunk via `import.meta.glob`), and mounts it.
 *
 * Islands whose props include `org.id` are mounted with the shared QueryClient +
 * realtime socket (`mountIsland`); the rest mount bare (`mountPlain`). This is the
 * one place island wiring lives — a new live view is just an `<Island>` tag plus
 * its component, with no per-feature booter file.
 */

const modules = import.meta.glob<{
  default: ComponentType<Record<string, unknown>>;
}>("/src/components/**/*.tsx");

const mountedRoots = new Map<HTMLElement, Root>();

function loaderFor(name: string) {
  const entry = Object.entries(modules).find(([path]) =>
    path.endsWith(`/${name}.tsx`),
  );
  return entry?.[1];
}

export function preloadIsland(name: string): void {
  void loaderFor(name)?.();
}

export function bootIslands(root: ParentNode = document, reveal = true): void {
  const els = root.querySelectorAll<HTMLElement>(
    "[data-island]:not([data-island-mounted])",
  );
  els.forEach((el) => {
    const name = el.dataset.island;
    if (!name) return;
    el.dataset.islandMounted = "1";

    const load = loaderFor(name);
    if (!load) {
      if (import.meta.env.DEV)
        console.error(`[island] no component found for "${name}"`);
      return;
    }

    const props = el.dataset.props
      ? (JSON.parse(el.dataset.props) as Record<string, unknown>)
      : {};

    void load().then((mod) => {
      if (!el.isConnected) return;
      const orgId = (props as { org?: { id?: string } }).org?.id;
      const mounted = orgId
        ? mountIsland(el, mod.default, props, { orgId }, reveal)
        : mountPlain(el, mod.default, props, reveal);
      mountedRoots.set(el, mounted);
    });
  });
}

export function unmountSwappedIslands(): void {
  mountedRoots.forEach((root, el) => {
    if (el.closest("[data-astro-transition-persist]")) return;
    root.unmount();
    mountedRoots.delete(el);
  });
}
