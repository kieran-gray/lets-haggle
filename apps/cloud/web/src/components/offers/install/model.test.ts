import { describe, expect, it } from "vitest";
import {
  offerIdManifest,
  widgetCspDirectives,
  widgetInstallSnippet,
  widgetLoaderSnippet,
} from "./model";

describe("widget install snippet", () => {
  it("builds an automatic launcher for one exact offer", () => {
    const snippet = widgetInstallSnippet({
      mode: "launcher",
      offerId: "ofr_live_123",
      position: "bl",
      buttonLabel: "Discuss this price",
      scriptUrl: "https://haggle.lets-haggle.com/v1/embed.js",
    });

    expect(snippet).toContain('data-lh-offer="ofr_live_123"');
    expect(snippet).toContain('data-lh-position="bl"');
    expect(snippet).toContain(
      'src="https://haggle.lets-haggle.com/v1/embed.js"',
    );
  });

  it("builds a merchant-owned button with a manual widget handle", () => {
    const snippet = widgetInstallSnippet({
      mode: "custom",
      offerId: "ofr_live_123",
      position: "br",
      buttonLabel: "Shape <this> package",
      scriptUrl: "https://haggle.lets-haggle.com/v1/embed.js",
    });

    expect(snippet).toContain("Shape &lt;this&gt; package");
    expect(snippet).toContain('data-lh-auto="false"');
    expect(snippet).toContain('offerId: "ofr_live_123"');
    expect(snippet).toContain("widget.open();");
  });

  it("documents the widget, realtime, and Turnstile CSP sources", () => {
    expect(
      widgetCspDirectives("https://haggle.lets-haggle.com/v1/embed.js"),
    ).toBe(
      "script-src 'self' https://haggle.lets-haggle.com https://challenges.cloudflare.com;\n" +
        "style-src 'self' 'unsafe-inline';\n" +
        "connect-src 'self' https://haggle.lets-haggle.com wss://haggle.lets-haggle.com https://challenges.cloudflare.com;\n" +
        "frame-src https://challenges.cloudflare.com;",
    );
  });

  it("separates one shared loader from several offer IDs", () => {
    expect(
      widgetLoaderSnippet("https://haggle.lets-haggle.com/v1/embed.js"),
    ).toContain('data-lh-auto="false"');
    expect(
      offerIdManifest([
        { name: "Focused project sprint", offerId: "ofr_sprint" },
        { name: "Campaign launch system", offerId: "ofr_campaign" },
        { name: "Annual creative partnership", offerId: "ofr_annual" },
      ]),
    ).toBe(
      "const letsHaggleOfferIds = {\n" +
        '  "Focused project sprint": "ofr_sprint",\n' +
        '  "Campaign launch system": "ofr_campaign",\n' +
        '  "Annual creative partnership": "ofr_annual"\n' +
        "};",
    );
  });
});
