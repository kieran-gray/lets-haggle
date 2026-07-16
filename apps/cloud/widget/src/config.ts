export interface WidgetTheme {
  primary?: string;
  onPrimary?: string;
  surface?: string;
  text?: string;
  muted?: string;
  border?: string;
  radius?: string;
  font?: string;
  scheme?: WidgetScheme;
}

export type WidgetScheme = "light" | "dark" | "auto";

export interface WidgetTurnstileConfig {
  sitekey: string;
}

export interface WidgetConfig {
  theme?: WidgetTheme;
  turnstile?: WidgetTurnstileConfig;
  offer?: PublicOffer;
  grant?: string;
  realtime?: boolean;
}

export interface PublicOfferItem {
  item_id: string;
  name: string;
  description?: string;
  unit_amount: number;
  quantity: number;
  required: boolean;
  customer_can_remove: boolean;
  customer_can_change_quantity: boolean;
  customer_can_suggest_unit_amount: boolean;
}

export interface PublicOffer {
  offer_id: string;
  config_version: number;
  name: string;
  merchant_display_name: string;
  currency: string;
  billing_mode: "one_time" | "subscription";
  billing_interval?: "month" | "year";
  checkout_mode: "stripe_hosted" | "merchant_managed";
  items: PublicOfferItem[];
  baseline_total: number;
  terms_version: string;
  terms_url: string;
  response_expectation_hours: number;
  theme: WidgetTheme;
}

export type Corner = "br" | "bl" | "tr" | "tl";

export type WidgetLayout = "float" | "inline";

export interface MountOptions {
  root: ShadowRoot;
  host: HTMLElement;
  endpoint: string;
  config: WidgetConfig;
  position: Corner;
  resumeEntry?: ResumeEntry;
  layout?: WidgetLayout;
}

export interface ResumeEntry {
  session_id: string;
  participant_token: string;
}

export interface WidgetApi {
  show(): void;
  hide(): void;
}

export const ROOT_VARS =
  ":host{--lh-primary:#315f73;--lh-on-primary:#fbf8f1;--lh-surface:#fbf8f1;" +
  "--lh-surface-2:#f1ece2;--lh-text:#24231f;--lh-muted:rgba(36,35,31,.6);" +
  "--lh-border:#d9d0c1;--lh-secondary:#87682f;--lh-success:#315f46;" +
  "--lh-radius:0.25rem;--lh-font:'JetBrains Mono'," +
  "ui-monospace,SFMono-Regular,Menlo,Consolas,monospace;}";

const THEME_VARS: [keyof WidgetTheme, string][] = [
  ["primary", "--lh-primary"],
  ["onPrimary", "--lh-on-primary"],
  ["surface", "--lh-surface"],
  ["text", "--lh-text"],
  ["muted", "--lh-muted"],
  ["border", "--lh-border"],
  ["radius", "--lh-radius"],
  ["font", "--lh-font"],
];

const autoThemeCleanup = new WeakMap<HTMLElement, () => void>();

function namedScheme(value: string | null): "light" | "dark" | null {
  if (!value) return null;
  const normalised = value.toLowerCase();
  if (normalised.includes("dark")) return "dark";
  if (normalised.includes("light")) return "light";
  return null;
}

function backgroundScheme(node: Element): "light" | "dark" | null {
  const match = getComputedStyle(node).backgroundColor.match(
    /rgba?\(\s*([\d.]+)[, ]+\s*([\d.]+)[, ]+\s*([\d.]+)(?:[, /]+\s*([\d.]+))?\s*\)/,
  );
  if (!match || (match[4] !== undefined && Number(match[4]) < 0.5)) return null;
  const [, r, g, b] = match.map(Number);
  return 0.2126 * r + 0.7152 * g + 0.0722 * b < 128 ? "dark" : "light";
}

function pageScheme(): "light" | "dark" | null {
  if (typeof document === "undefined") return null;
  const nodes = [document.documentElement, document.body].filter(
    (node): node is HTMLElement => Boolean(node),
  );
  for (const node of nodes) {
    for (const value of [
      node.getAttribute("data-theme"),
      node.getAttribute("data-color-scheme"),
      node.className,
    ]) {
      const scheme = namedScheme(value);
      if (scheme) return scheme;
    }
  }
  for (const node of nodes) {
    const declared = getComputedStyle(node)
      .colorScheme.toLowerCase()
      .split(/\s+/)[0];
    if (declared === "light" || declared === "dark") return declared;
  }
  for (const node of nodes) {
    const scheme = backgroundScheme(node);
    if (scheme) return scheme;
  }
  return null;
}

function watchAutoTheme(host: HTMLElement): void {
  const media = window.matchMedia("(prefers-color-scheme: dark)");
  const sync = () =>
    host.setAttribute(
      "data-lh-scheme",
      pageScheme() ?? (media.matches ? "dark" : "light"),
    );
  const observer = new MutationObserver(sync);
  observer.observe(document.documentElement, {
    attributes: true,
    attributeFilter: ["class", "style", "data-theme", "data-color-scheme"],
  });
  if (document.body)
    observer.observe(document.body, {
      attributes: true,
      attributeFilter: ["class", "style", "data-theme", "data-color-scheme"],
    });
  media.addEventListener("change", sync);
  sync();
  autoThemeCleanup.set(host, () => {
    observer.disconnect();
    media.removeEventListener("change", sync);
  });
}

export function applyTheme(host: HTMLElement, theme?: WidgetTheme): void {
  autoThemeCleanup.get(host)?.();
  autoThemeCleanup.delete(host);
  if (theme) {
    for (const [field, cssVar] of THEME_VARS) {
      const value = theme[field];
      if (typeof value === "string" && value.length > 0)
        host.style.setProperty(cssVar, value);
    }
  }
  if (theme?.scheme === "auto" && typeof window !== "undefined") {
    watchAutoTheme(host);
  } else if (theme?.scheme) {
    host.setAttribute("data-lh-scheme", theme.scheme);
  } else {
    host.removeAttribute("data-lh-scheme");
  }
}

export async function fetchConfig(
  endpoint: string,
  offerId: string,
  signal?: AbortSignal,
): Promise<WidgetConfig> {
  try {
    const res = await fetch(`${endpoint}/v1/embed/bootstrap`, {
      method: "POST",
      headers: { "Content-Type": "application/json" },
      body: JSON.stringify({ offer_id: offerId }),
      signal,
    });
    if (!res.ok) return {};
    return (await res.json()) as WidgetConfig;
  } catch {
    return {};
  }
}
