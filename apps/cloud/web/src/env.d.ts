/// <reference types="astro/client" />
/// <reference types="@clerk/astro/env" />

interface Env {
  BACKEND: {
    fetch(input: RequestInfo | URL, init?: RequestInit): Promise<Response>;
  };
}

type Runtime = import("@astrojs/cloudflare").Runtime<Env>;

declare namespace App {
  // eslint-disable-next-line @typescript-eslint/no-empty-object-type
  interface Locals extends Runtime {}
}
