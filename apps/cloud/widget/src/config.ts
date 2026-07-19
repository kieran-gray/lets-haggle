import type { PublicOffer } from "./contracts";

export type { PublicOffer, PublicOfferItem } from "./contracts";

export interface WidgetTurnstileConfig {
  sitekey: string;
}

export interface WidgetConfig {
  turnstile?: WidgetTurnstileConfig;
  offer?: PublicOffer;
  grant?: string;
  realtime?: boolean;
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
