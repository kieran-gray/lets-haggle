import type { MountOptions, ResumeEntry, WidgetApi } from "./config";
import type { CustomerCommand, CustomerSession, DraftItem } from "./contracts";
import { createDraft } from "./draft";
import { lockPage, trapFocus } from "./app/dialog";
import { createEntryView } from "./app/entry-view";
import {
  createRealtimeConnection,
  isNewerRealtimeSnapshot,
} from "./app/realtime";
import { createSessionView } from "./app/session-view";
import { APP_CSS } from "./app/styles";
import { el, loadFont, notice } from "./app/ui";

export function mount(opts: MountOptions): WidgetApi {
  loadFont();
  const style = el("style");
  style.textContent = APP_CSS;
  const backdrop = el("div", "lh-backdrop");
  const panel = el("section", "lh-panel");
  panel.setAttribute("role", "dialog");
  panel.setAttribute("aria-modal", "true");
  panel.setAttribute("aria-label", "Lets Haggle offer");
  const header = el("header", "lh-header");
  const brand = el("div", "lh-brand");
  const mark = el("span", "lh-mark");
  const brandCopy = el("div");
  const brandName = el("strong");
  brandName.textContent = "Lets Haggle";
  const merchant = el("span");
  merchant.textContent =
    opts.config.offer?.merchant_display_name ?? "Offer desk";
  brandCopy.append(brandName, merchant);
  brand.append(mark, brandCopy);
  const close = el("button", "lh-close");
  close.type = "button";
  close.setAttribute("aria-label", "Close offer");
  close.textContent = "×";
  header.append(brand, close);
  const body = el("main", "lh-body");
  panel.append(header, body);
  const demoCoach = el("aside", "lh-demo-coach");
  demoCoach.hidden = true;
  demoCoach.setAttribute("aria-live", "polite");
  opts.root.append(style, backdrop, panel, demoCoach);

  const offer = opts.config.offer;
  const grant = opts.config.grant;
  const localDemo =
    opts.config.turnstile?.sitekey.startsWith("local-demo") ?? false;
  let open = false;
  let session: CustomerSession | null = null;
  let entry: ResumeEntry | null = opts.resumeEntry ?? null;
  let draft: DraftItem[] = [];
  let previousFocus: HTMLElement | null = null;
  let releasePageLock: (() => void) | null = null;

  const hideDemoCoach = () => {
    demoCoach.hidden = true;
    demoCoach.dataset.open = "false";
  };

  const showDemoCoach = (step: string, instruction: string) => {
    if (!localDemo) return;
    const label = el("strong");
    label.textContent = `Demo guide · ${step}`;
    const copy = el("span");
    copy.textContent = instruction;
    demoCoach.replaceChildren(label, copy);
    demoCoach.hidden = false;
    demoCoach.dataset.open = String(open);
  };

  const replace = (node: HTMLElement) => {
    body.replaceChildren(node);
    hideDemoCoach();
  };

  const renderUnavailable = () => {
    const card = el("section", "lh-card");
    const heading = el("h2");
    heading.textContent = "This offer is not available right now";
    const copy = el("p");
    copy.textContent = "Ask the merchant for an updated offer link.";
    card.append(heading, copy);
    replace(card);
  };

  const resetDraft = () => {
    if (session) draft = createDraft(session);
  };

  const command = async (payload: CustomerCommand) => {
    if (!entry) return;
    const response = await fetch(
      `${opts.endpoint}/v1/haggles/${encodeURIComponent(entry.session_id)}/command`,
      {
        method: "POST",
        headers: {
          "Content-Type": "application/json",
          Authorization: `Bearer ${entry.participant_token}`,
        },
        body: JSON.stringify(payload),
      },
    );
    const result = (await response
      .json()
      .catch(() => ({}))) as CustomerSession & {
      message?: string;
    };
    if (!response.ok)
      throw new Error(
        result.message ?? "The haggle could not be updated. Please try again",
      );
    session = result;
    resetDraft();
    renderSession();
  };

  const renderSession = () => {
    if (!session) return;
    merchant.textContent = session.merchant_display_name;
    replace(
      createSessionView({
        session,
        draft,
        runCommand: command,
      }),
    );
    if (
      localDemo &&
      session.allowed_actions.make_counterproposal &&
      session.current_proposal.proposal_version === 1
    )
      showDemoCoach(
        "Step 2 of 4",
        "Update the prices or add an optional extra to shape the package.",
      );
    body.scrollTop = 0;
  };

  const realtime = createRealtimeConnection({
    eligible: () =>
      opts.config.realtime !== false &&
      Boolean(
        entry &&
          open &&
          session &&
          ["active", "agreed"].includes(session.lifecycle),
      ),
    createSocket: () => {
      if (!entry) throw new Error("A participant session is required");
      const url = new URL(
        `${opts.endpoint}/v1/haggles/${encodeURIComponent(entry.session_id)}/connect`,
      );
      url.protocol = url.protocol === "https:" ? "wss:" : "ws:";
      return new WebSocket(url, [
        "lets-haggle",
        `lh-token.${entry.participant_token}`,
      ]);
    },
    receive: (data) => {
      try {
        const message = JSON.parse(String(data)) as {
          type?: string;
          data?: CustomerSession;
        };
        if (
          message.type === "snapshot" &&
          message.data &&
          isNewerRealtimeSnapshot(
            session?.session_version,
            message.data.session_version,
          )
        ) {
          session = message.data;
          resetDraft();
          renderSession();
        }
      } catch {
        return;
      }
    },
  });

  const loadSession = async (retry = false) => {
    if (!entry) return;
    for (let attempt = 0; attempt < (retry ? 24 : 1); attempt += 1) {
      const response = await fetch(
        `${opts.endpoint}/v1/haggles/${encodeURIComponent(entry.session_id)}/query`,
        {
          method: "POST",
          headers: { Authorization: `Bearer ${entry.participant_token}` },
        },
      );
      if (response.ok) {
        session = (await response.json()) as CustomerSession;
        merchant.textContent = session.merchant_display_name;
        resetDraft();
        renderSession();
        realtime.start();
        return;
      }
      if (response.status !== 404 || !retry) break;
      await new Promise((resolve) => window.setTimeout(resolve, 250));
    }
    replace(
      notice(
        "The negotiation is taking a little longer to open. You can close this window and use the return email shortly.",
        true,
      ),
    );
  };

  const renderEntry = () => {
    if (!offer || !grant) return renderUnavailable();
    replace(
      createEntryView({
        offer,
        grant,
        endpoint: opts.endpoint,
        sitekey: opts.config.turnstile?.sitekey,
        localDemo,
        onOpening() {
          replace(
            notice(
              "Your negotiation is opening. Keep this window available for the first proposal.",
            ),
          );
        },
        async onCreated(result) {
          entry = result;
          await loadSession(true);
        },
      }),
    );
  };

  const setOpen = (value: boolean) => {
    if (open === value) return;
    open = value;
    panel.dataset.open = String(value);
    backdrop.dataset.open = String(value);
    demoCoach.dataset.open = String(value && !demoCoach.hidden);
    if (value) {
      previousFocus =
        document.activeElement instanceof HTMLElement
          ? document.activeElement
          : null;
      releasePageLock = lockPage();
      if (session) {
        renderSession();
        realtime.start();
      } else if (entry) {
        replace(
          notice("Restoring your negotiation from the secure return link."),
        );
        void loadSession(true);
      } else renderEntry();
      window.setTimeout(() => {
        const target =
          body.querySelector<HTMLElement>("[data-autofocus]") ??
          body.querySelector<HTMLElement>(
            "input:not(:disabled),button:not(:disabled),a[href]",
          );
        (target ?? close).focus();
      }, 0);
    } else {
      realtime.stop();
      releasePageLock?.();
      releasePageLock = null;
      previousFocus?.focus();
      previousFocus = null;
      opts.root.dispatchEvent(
        new CustomEvent("lh:close", { bubbles: true, composed: true }),
      );
    }
  };

  close.addEventListener("click", () => setOpen(false));
  backdrop.addEventListener("click", () => setOpen(false));
  panel.addEventListener("keydown", (event) => {
    if (event.key === "Escape") setOpen(false);
    else trapFocus(panel, event);
  });

  return {
    show: () => setOpen(true),
    hide: () => setOpen(false),
  };
}
