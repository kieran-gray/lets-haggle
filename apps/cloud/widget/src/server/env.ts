export interface KVNamespace {
  get(key: string): Promise<string | null>;
  put(
    key: string,
    value: string,
    options?: { expirationTtl?: number },
  ): Promise<void>;
  delete(key: string): Promise<void>;
}

export interface Fetcher {
  fetch(input: string, init?: RequestInit): Promise<Response>;
}

export interface HaggleEnv {
  WIDGET_KV?: KVNamespace;
  CONTROL_PLANE?: Fetcher;
  HAGGLE_GATEWAY_SECRET?: string;
  HAGGLE_TOKEN_SECRET?: string;
  HAGGLE_CONTACT_ENCRYPTION_SECRET?: string;
  CLOUDFLARE_SITEVERIFY_URL?: string;
  CLOUDFLARE_TURNSTILE_SECRET_KEY?: string;
  CLOUDFLARE_TURNSTILE_SITE_KEY?: string;
}

export type GatewayEnv = HaggleEnv & {
  CONTROL_PLANE: Fetcher;
  HAGGLE_GATEWAY_SECRET: string;
  HAGGLE_TOKEN_SECRET: string;
};

export type EntryEnv = GatewayEnv & {
  WIDGET_KV: KVNamespace;
  HAGGLE_CONTACT_ENCRYPTION_SECRET: string;
  CLOUDFLARE_SITEVERIFY_URL: string;
  CLOUDFLARE_TURNSTILE_SECRET_KEY: string;
  CLOUDFLARE_TURNSTILE_SITE_KEY: string;
};

export function gatewayConfigured(env: HaggleEnv): env is GatewayEnv {
  return Boolean(
    env.CONTROL_PLANE && env.HAGGLE_GATEWAY_SECRET && env.HAGGLE_TOKEN_SECRET,
  );
}

export function entryConfigured(env: HaggleEnv): env is EntryEnv {
  return Boolean(
    gatewayConfigured(env) &&
    env.WIDGET_KV &&
    env.HAGGLE_CONTACT_ENCRYPTION_SECRET &&
    env.CLOUDFLARE_SITEVERIFY_URL &&
    env.CLOUDFLARE_TURNSTILE_SECRET_KEY &&
    env.CLOUDFLARE_TURNSTILE_SITE_KEY,
  );
}
