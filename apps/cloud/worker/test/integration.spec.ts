import { SELF } from "cloudflare:test";
import { describe, it, expect } from "vitest";

describe("Worker", () => {
  describe("General", () => {
    it("responds with 404 for unknown routes", async () => {
      const response = await SELF.fetch("http://example.com/unknown-route");
      expect(response.status).toBe(404);
    });
  });

  describe("CORS", () => {
    it("handles OPTIONS request for CORS preflight on /api/v1/command", async () => {
      const response = await SELF.fetch("http://example.com/api/v1/command", {
        method: "OPTIONS",
        headers: {
          Origin: "http://localhost:5173",
        },
      });

      expect(response.status).toBe(200);
      expect(response.headers.get("Access-Control-Allow-Origin")).toBe(
        "http://localhost:5173",
      );
      expect(response.headers.get("Access-Control-Allow-Methods")).toBe(
        "GET, POST, OPTIONS",
      );
      expect(response.headers.get("Access-Control-Allow-Headers")).toBe(
        "Content-Type, Authorization",
      );
    });

    it("reflects allowed origin on /api/v1/command", async () => {
      const response = await SELF.fetch("http://example.com/api/v1/command", {
        method: "OPTIONS",
        headers: {
          Origin: "http://localhost:5174",
        },
      });

      expect(response.status).toBe(200);
      expect(response.headers.get("Access-Control-Allow-Origin")).toBe(
        "http://localhost:5174",
      );
    });

    it("blocks requests from disallowed origins", async () => {
      const response = await SELF.fetch("http://example.com/api/v1/command", {
        method: "POST",
        headers: {
          "Content-Type": "application/json",
          Origin: "http://evil.com",
          Authorization: "Bearer SUCCESS-token",
        },
        body: JSON.stringify({}),
      });

      expect(response.status).toBe(403);
      expect(response.headers.get("Access-Control-Allow-Origin")).toBeNull();
    });
  });

  describe("Authentication", () => {
    it("rejects requests without Authorization header", async () => {
      const response = await SELF.fetch("http://example.com/api/v1/command", {
        method: "POST",
        headers: {
          "Content-Type": "application/json",
          Origin: "http://localhost:5173",
        },
        body: JSON.stringify({}),
      });

      expect(response.status).toBe(401);
      expect(await response.text()).toContain("Unauthorised");
    });

    it("rejects requests with invalid Authorization token", async () => {
      const response = await SELF.fetch("http://example.com/api/v1/command", {
        method: "POST",
        headers: {
          "Content-Type": "application/json",
          Origin: "http://localhost:5173",
          Authorization: "Bearer invalid-token",
        },
        body: JSON.stringify({}),
      });

      expect(response.status).toBe(403);
      expect(await response.text()).toContain("User verification failed");
    });

    it("rejects the organisation websocket route without auth", async () => {
      const response = await SELF.fetch(
        "http://example.com/api/v1/connect-org",
        {
          method: "GET",
          headers: {
            Origin: "http://localhost:5173",
          },
        },
      );

      expect(response.status).toBe(401);
    });

    it("rejects POST /api/v1/command without auth", async () => {
      const response = await SELF.fetch("http://example.com/api/v1/command", {
        method: "POST",
        headers: {
          "Content-Type": "application/json",
          Origin: "http://localhost:5173",
        },
        body: JSON.stringify({}),
      });

      expect(response.status).toBe(401);
    });

    it("rejects POST /api/v1/query without auth", async () => {
      const response = await SELF.fetch("http://example.com/api/v1/query", {
        method: "POST",
        headers: {
          "Content-Type": "application/json",
          Origin: "http://localhost:5173",
        },
        body: JSON.stringify({}),
      });

      expect(response.status).toBe(401);
    });
  });

  describe("Authenticated Routes", () => {
    it("reaches the authenticated organisation websocket upgrade boundary", async () => {
      const response = await SELF.fetch(
        "http://example.com/api/v1/connect-org",
        {
          method: "GET",
          headers: {
            Origin: "http://localhost:5173",
            "Sec-WebSocket-Protocol":
              "base64url.bearer.authorization.lets-haggle.app.SUCCESS-token",
          },
        },
      );

      expect(response.status).toBe(426);
    });
  });

  describe("Organisation offers", () => {
    const headers = {
      "Content-Type": "application/json",
      Origin: "http://localhost:5173",
      Authorization: "Bearer SUCCESS-token",
    };

    const configuration = {
      name: "Platform package",
      merchant_display_name: "Acme",
      currency: "gbp",
      billing_mode: "subscription",
      billing_interval: "month",
      checkout: {
        mode: "stripe_hosted",
        stripe_connected_account_id: "acct_test",
        success_url: "https://shop.example.com/checkout/success",
        cancel_url: "https://shop.example.com/checkout/cancel",
      },
      catalog_snapshot: [
        {
          item_id: "itm_platform",
          stripe_product_id: "prod_test",
          stripe_price_id: "price_test",
          name: "Platform",
          description: "One customer-visible package",
          unit_amount: 24900,
          quantity: 1,
          required: true,
        },
      ],
      policy: [
        {
          item_id: "itm_platform",
          customer_can_remove: false,
          minimum_quantity: 1,
          maximum_quantity: 2,
          customer_can_suggest_unit_amount: true,
          minimum_unit_amount: 19900,
          maximum_unit_amount: 24900,
          unit_amount_increment: 100,
          depends_on: [],
        },
      ],
      allowed_origins: ["https://shop.example.com"],
      terms_version: "terms_1",
      terms_url: "https://example.com/terms",
      response_expectation_hours: 24,
      theme: {
        primary: "#315b78",
        surface: "#fffaf0",
        text: "#262421",
        muted: "#77716a",
        border: "#d8d0c4",
      },
    };

    const command = (type: string, payload: Record<string, unknown>) =>
      SELF.fetch("http://example.com/api/v1/command", {
        method: "POST",
        headers,
        body: JSON.stringify({
          type: "Offer",
          payload: {
            type,
            payload: { organisation_id: "org_test", ...payload },
          },
        }),
      });

    it("reflects updates and pauses through strong public reads", async () => {
      const create = await command("CreateOffer", { configuration });
      expect(create.status).toBe(200);
      const { offer_id: offerId } = (await create.json()) as {
        offer_id: string;
      };

      const activate = await command("ActivateOffer", {
        offer_id: offerId,
        expected_config_version: 1,
      });
      expect(activate.status).toBe(200);

      const publicUrl = `http://example.com/api/v1/public/offers/${encodeURIComponent(offerId)}`;
      const firstRead = await SELF.fetch(publicUrl);
      expect(firstRead.status).toBe(200);
      expect(await firstRead.json()).toMatchObject({
        offer_id: offerId,
        config_version: 1,
        name: "Platform package",
      });

      const update = await command("UpdateOffer", {
        offer_id: offerId,
        expected_config_version: 1,
        configuration: { ...configuration, name: "Updated platform package" },
      });
      expect(update.status).toBe(200);

      const updatedRead = await SELF.fetch(publicUrl);
      expect(updatedRead.status).toBe(200);
      expect(await updatedRead.json()).toMatchObject({
        offer_id: offerId,
        config_version: 2,
        name: "Updated platform package",
      });

      const pause = await command("PauseOffer", { offer_id: offerId });
      expect(pause.status).toBe(200);
      expect((await SELF.fetch(publicUrl)).status).toBe(404);
    });
  });

  describe("Haggle sessions", () => {
    const ownerHeaders = {
      "Content-Type": "application/json",
      Origin: "http://localhost:5173",
      Authorization: "Bearer SUCCESS-token",
    };
    const gatewayHeaders = {
      "Content-Type": "application/json",
      "X-Lets-Haggle-Gateway": "changeme",
    };
    const configuration = {
      name: "Platform package",
      merchant_display_name: "Acme",
      currency: "gbp",
      billing_mode: "subscription",
      billing_interval: "month",
      checkout: {
        mode: "stripe_hosted",
        stripe_connected_account_id: "acct_test",
        success_url: "https://shop.example.com/checkout/success",
        cancel_url: "https://shop.example.com/checkout/cancel",
      },
      catalog_snapshot: [
        {
          item_id: "itm_platform",
          stripe_product_id: "prod_test",
          stripe_price_id: "price_test",
          name: "Platform",
          description: "One customer-visible package",
          unit_amount: 24_900,
          quantity: 1,
          required: true,
        },
      ],
      policy: [
        {
          item_id: "itm_platform",
          customer_can_remove: false,
          minimum_quantity: 1,
          maximum_quantity: 2,
          customer_can_suggest_unit_amount: true,
          minimum_unit_amount: 19_900,
          maximum_unit_amount: 24_900,
          unit_amount_increment: 100,
          depends_on: [],
        },
      ],
      allowed_origins: ["https://shop.example.com"],
      terms_version: "terms_1",
      terms_url: "https://example.com/terms",
      response_expectation_hours: 24,
      theme: {
        primary: "#315b78",
        surface: "#fffaf0",
        text: "#262421",
        muted: "#77716a",
        border: "#d8d0c4",
      },
    };
    const sessionId = "hgl_live.AAAAAAAAAAAAAAAAAAAAAA";
    const participantId = "cus_test";

    const ownerCommand = (type: string, payload: Record<string, unknown>) =>
      SELF.fetch("http://example.com/api/v1/command", {
        method: "POST",
        headers: ownerHeaders,
        body: JSON.stringify({
          type:
            type === "CreateOffer" || type === "ActivateOffer"
              ? "Offer"
              : "HaggleSession",
          payload: {
            type,
            payload: { organisation_id: "org_test", ...payload },
          },
        }),
      });

    const ownerQuery = (type: string, payload: Record<string, unknown>) =>
      SELF.fetch("http://example.com/api/v1/query", {
        method: "POST",
        headers: ownerHeaders,
        body: JSON.stringify({
          type: "HaggleSession",
          payload: {
            type,
            payload: { organisation_id: "org_test", ...payload },
          },
        }),
      });

    const customerCommand = (type: string, payload: Record<string, unknown>) =>
      SELF.fetch(
        `http://example.com/api/v1/internal/haggles/${sessionId}/command`,
        {
          method: "POST",
          headers: gatewayHeaders,
          body: JSON.stringify({
            participant_id: participantId,
            token_version: 1,
            command: {
              type: "HaggleSession",
              payload: {
                type,
                payload: {
                  organisation_id: "org_test",
                  session_id: sessionId,
                  ...payload,
                },
              },
            },
          }),
        },
      );

    const customerQuery = () =>
      SELF.fetch(
        `http://example.com/api/v1/internal/haggles/${sessionId}/query`,
        {
          method: "POST",
          headers: gatewayHeaders,
          body: JSON.stringify({
            participant_id: participantId,
            token_version: 1,
            query: {
              type: "HaggleSession",
              payload: {
                type: "GetCustomerHaggle",
                payload: {
                  organisation_id: "org_test",
                  session_id: sessionId,
                },
              },
            },
          }),
        },
      );

    it("preserves exact terms through two-party counters and reconnects", async () => {
      const create = await ownerCommand("CreateOffer", { configuration });
      expect(create.status).toBe(200);
      const { offer_id: offerId } = (await create.json()) as {
        offer_id: string;
      };
      expect(
        (
          await ownerCommand("ActivateOffer", {
            offer_id: offerId,
            expected_config_version: 1,
          })
        ).status,
      ).toBe(200);

      const sessionRequest = await SELF.fetch(
        "http://example.com/api/v1/internal/session-requests",
        {
          method: "POST",
          headers: gatewayHeaders,
          body: JSON.stringify({
            type: "SessionRequest",
            payload: {
              type: "RequestHaggleSession",
              payload: {
                organisation_id: "org_test",
                request_id: "req_test",
                offer_id: offerId,
                expected_config_version: 1,
                origin: "https://shop.example.com",
                session_id: sessionId,
                customer_participant_id: participantId,
                customer_contact_email_ciphertext: "v1.contact",
                customer_contact_display: "b***@example.com",
                customer_email_hmac: "contact-hmac",
                customer_resume_secret_ciphertext: "v1.resume",
                customer_resume_secret_hash: "resume-hash",
              },
            },
          }),
        },
      );
      expect(sessionRequest.status).toBe(200);

      let initialCustomer = await customerQuery();
      for (
        let attempt = 0;
        attempt < 20 && initialCustomer.status !== 200;
        attempt += 1
      ) {
        await new Promise((resolve) => setTimeout(resolve, 10));
        initialCustomer = await customerQuery();
      }
      expect(initialCustomer.status).toBe(200);
      expect(await initialCustomer.json()).toMatchObject({
        session_version: 1,
        turn: "customer",
        current_proposal: { proposal_version: 1, total: 24_900 },
      });

      const customerCounter = await customerCommand("MakeCounterProposal", {
        command_id: "customer-counter-1",
        expected_session_version: 1,
        based_on_proposal_version: 1,
        proposal: {
          items: [
            {
              item_id: "itm_platform",
              included: true,
              quantity: 1,
              unit_amount: 21_900,
            },
          ],
          note: "Can we meet here?",
        },
      });
      expect(customerCounter.status).toBe(200);
      expect(await customerCounter.json()).toMatchObject({
        session_version: 2,
        turn: "owner",
        current_proposal: { proposal_version: 2, total: 21_900 },
      });

      const ownerReconnect = await ownerQuery("GetOwnerHaggle", {
        session_id: sessionId,
      });
      expect(ownerReconnect.status).toBe(200);
      expect(await ownerReconnect.json()).toMatchObject({
        session_version: 2,
        turn: "owner",
        current_proposal: { proposal_version: 2, total: 21_900 },
      });

      const ownerCounter = await ownerCommand("MakeCounterProposal", {
        session_id: sessionId,
        command_id: "owner-counter-1",
        expected_session_version: 2,
        based_on_proposal_version: 2,
        proposal: {
          items: [
            {
              item_id: "itm_platform",
              included: true,
              quantity: 1,
              unit_amount: 22_900,
            },
          ],
          note: "This is our best price.",
        },
      });
      expect(ownerCounter.status).toBe(200);
      const ownerView = (await ownerCounter.json()) as {
        session_version: number;
        current_proposal: {
          proposal_version: number;
          terms_hash: string;
          total: number;
        };
      };
      expect(ownerView).toMatchObject({
        session_version: 3,
        current_proposal: { proposal_version: 3, total: 22_900 },
      });

      const customerReconnect = await customerQuery();
      expect(customerReconnect.status).toBe(200);
      expect(await customerReconnect.json()).toMatchObject({
        session_version: 3,
        turn: "customer",
        current_proposal: {
          proposal_version: 3,
          terms_hash: ownerView.current_proposal.terms_hash,
          total: 22_900,
        },
      });

      const accepted = await customerCommand("AcceptProposal", {
        command_id: "customer-accept-1",
        expected_session_version: 3,
        proposal_version: 3,
        terms_hash: ownerView.current_proposal.terms_hash,
      });
      expect(accepted.status).toBe(200);
      const acceptedView = (await accepted.json()) as {
        lifecycle: string;
        session_version: number;
        agreement: {
          agreement_id: string;
          agreement_version: number;
          terms_hash: string;
          proposal: { proposal_version: number; total: number };
        };
        checkout: { mode: string; status: string };
      };
      expect(acceptedView).toMatchObject({
        lifecycle: "agreed",
        session_version: 4,
        agreement: {
          agreement_version: 4,
          accepted_by: "customer",
          terms_hash: ownerView.current_proposal.terms_hash,
          proposal: { proposal_version: 3, total: 22_900 },
        },
        checkout: { mode: "stripe_hosted", status: "preparing" },
      });

      const agreementUrl = `http://example.com/api/v1/agreements/${encodeURIComponent(acceptedView.agreement.agreement_id)}`;
      expect((await SELF.fetch(agreementUrl)).status).toBe(404);
      expect(
        (
          await SELF.fetch(agreementUrl, {
            headers: { Authorization: "Bearer wrong-merchant-key-value" },
          })
        ).status,
      ).toBe(404);
      const agreementResponse = await SELF.fetch(agreementUrl, {
        headers: {
          Authorization: "Bearer lh_test_merchant_agreement_key",
        },
      });
      expect(agreementResponse.status).toBe(200);
      const merchantAgreement = (await agreementResponse.json()) as Record<
        string,
        unknown
      >;
      expect(merchantAgreement).toMatchObject({
        agreement_id: acceptedView.agreement.agreement_id,
        organisation_id: "org_test",
        session_id: sessionId,
        total: 22_900,
        terms_hash: ownerView.current_proposal.terms_hash,
        checkout_mode: "stripe_hosted",
        stripe_connected_account_id: "acct_test",
        items: [
          {
            item_id: "itm_platform",
            stripe_product_id: "prod_test",
            quantity: 1,
            unit_amount: 22_900,
            line_total: 22_900,
          },
        ],
      });
      expect(merchantAgreement).not.toHaveProperty(
        "customer_contact_email_ciphertext",
      );
      expect(merchantAgreement).not.toHaveProperty(
        "private_offer_configuration",
      );

      const finalOwnerReconnect = await ownerQuery("GetOwnerHaggle", {
        session_id: sessionId,
      });
      expect(finalOwnerReconnect.status).toBe(200);
      expect(await finalOwnerReconnect.json()).toMatchObject({
        lifecycle: "agreed",
        session_version: 4,
        agreement: {
          terms_hash: ownerView.current_proposal.terms_hash,
          proposal: { proposal_version: 3, total: 22_900 },
        },
      });

      let projectedAgreement = false;
      for (let attempt = 0; attempt < 20 && !projectedAgreement; attempt += 1) {
        const inbox = await ownerQuery("ListOwnerHaggles", {});
        if (inbox.status === 200) {
          const view = (await inbox.json()) as {
            rows: Array<{ session_id: string; lifecycle: string }>;
          };
          projectedAgreement = view.rows.some(
            (row) => row.session_id === sessionId && row.lifecycle === "agreed",
          );
        }
        if (!projectedAgreement)
          await new Promise((resolve) => setTimeout(resolve, 10));
      }
      expect(projectedAgreement).toBe(true);
    });
  });
});
