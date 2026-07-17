import {
  applyTheme,
  fetchConfig,
  ROOT_VARS,
  type Corner,
  type MountOptions,
  type WidgetApi,
  type WidgetConfig,
} from "./config";

declare const __LH_APP_FILE__: string;

interface AppModule {
  mount(opts: MountOptions): WidgetApi;
}

interface InitOptions {
  offerId?: string;
  endpoint?: string;
  position?: Corner;
  launcher?: boolean;
}

interface WidgetHandle {
  open(): Promise<void>;
  close(): void;
  destroy(): void;
}

interface LetsHaggleApi {
  init(opts: InitOptions): WidgetHandle | undefined;
  open(): Promise<void>;
  close(): void;
}

declare global {
  interface Window {
    LetsHaggle?: LetsHaggleApi;
  }
}

const scriptEl = document.currentScript as HTMLScriptElement | null;
const DEFAULT_ENDPOINT = scriptEl?.src
  ? new URL(scriptEl.src).origin
  : window.location.origin;
const appUrl = new URL(__LH_APP_FILE__, scriptEl?.src ?? window.location.href)
  .href;

let appModule: Promise<AppModule> | null = null;
function loadApp(): Promise<AppModule> {
  if (!appModule) appModule = import(appUrl) as Promise<AppModule>;
  return appModule;
}

function idle(cb: () => void): void {
  if (typeof window.requestIdleCallback === "function")
    window.requestIdleCallback(() => cb());
  else window.setTimeout(cb, 200);
}

const POSITIONS: Record<Corner, string> = {
  br: "right:20px;bottom:20px;",
  bl: "left:20px;bottom:20px;",
  tr: "right:20px;top:20px;",
  tl: "left:20px;top:20px;",
};

const LAUNCHER_CSS =
  ROOT_VARS +
  ".lh-launcher{all:unset;box-sizing:border-box;cursor:pointer;display:flex;" +
  "align-items:center;justify-content:center;width:54px;height:54px;" +
  "border-radius:var(--lh-radius);background:var(--lh-primary);" +
  "color:var(--lh-on-primary);box-shadow:0 2px 10px rgba(20,24,31,.16);" +
  "transition:filter .15s ease;}" +
  ".lh-launcher:hover{filter:brightness(1.06);}" +
  ".lh-launcher svg{width:24px;height:24px;}";

const LAUNCHER_ICON =
  '<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" ' +
  'stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">' +
  '<path d="M4 7h13m0 0-3-3m3 3-3 3"/><path d="M20 17H7m0 0 3-3m-3 3 3 3"/>' +
  '<path d="M12 4v16" opacity=".45"/></svg>';

function boot(opts: InitOptions): WidgetHandle | undefined {
  const offerId = opts.offerId;
  if (!offerId) return;
  const resolvedOfferId = offerId;
  const endpoint = (opts.endpoint ?? DEFAULT_ENDPOINT).replace(/\/+$/, "");
  const position: Corner = opts.position ?? "br";

  const container = document.createElement("div");
  container.style.cssText =
    "position:fixed;z-index:2147483000;" + POSITIONS[position];
  const root = container.attachShadow({ mode: "open" });
  (document.body ?? document.documentElement).appendChild(container);

  const style = document.createElement("style");
  style.textContent = LAUNCHER_CSS;
  root.appendChild(style);

  const launcher =
    opts.launcher === false ? null : document.createElement("button");
  if (launcher) {
    launcher.className = "lh-launcher";
    launcher.setAttribute("aria-label", "Open Lets Haggle offer");
    launcher.innerHTML = LAUNCHER_ICON;
    root.appendChild(launcher);
  }

  let config: WidgetConfig = {};
  let configPromise: Promise<WidgetConfig> | null = null;
  let api: WidgetApi | null = null;
  let open = false;

  function loadConfig(): Promise<WidgetConfig> {
    if (!configPromise) {
      configPromise = fetchConfig(endpoint, resolvedOfferId).then((loaded) => {
        config = loaded;
        applyTheme(container, loaded.theme);
        launcher?.setAttribute("aria-label", "Open Lets Haggle offer");
        return loaded;
      });
    }
    return configPromise;
  }

  async function ensureApp(): Promise<WidgetApi> {
    if (!api) {
      const [mod] = await Promise.all([loadApp(), loadConfig()]);
      api = mod.mount({
        root,
        host: container,
        endpoint,
        config,
        position,
      });
    }
    return api;
  }

  const handle: WidgetHandle = {
    async open() {
      open = true;
      if (launcher) launcher.style.display = "none";
      const app = await ensureApp();
      app.show();
    },
    close() {
      open = false;
      if (launcher) launcher.style.display = "";
      api?.hide();
    },
    destroy() {
      api?.hide();
      container.remove();
      if (defaultWidget === handle) defaultWidget = undefined;
    },
  };

  launcher?.addEventListener("click", () => {
    if (open) handle.close();
    else void handle.open();
  });
  root.addEventListener("lh:close", () => handle.close());

  idle(() => {
    loadApp().catch(() => undefined);
    loadConfig().catch(() => undefined);
  });

  return handle;
}

let defaultWidget: WidgetHandle | undefined;

function init(opts: InitOptions): WidgetHandle | undefined {
  const widget = boot(opts);
  if (widget && !defaultWidget) defaultWidget = widget;
  return widget;
}

window.LetsHaggle = {
  init,
  async open() {
    await defaultWidget?.open();
  },
  close() {
    defaultWidget?.close();
  },
};

const embedDataset = scriptEl?.dataset;
const embedKey = embedDataset?.lhOffer;
if (
  embedDataset &&
  embedKey &&
  embedDataset.lhAuto !== "false"
) {
  init({
    offerId: embedKey,
    endpoint: embedDataset.lhEndpoint,
    position: embedDataset.lhPosition as Corner | undefined,
    launcher: embedDataset.lhLauncher !== "false",
  });
}
