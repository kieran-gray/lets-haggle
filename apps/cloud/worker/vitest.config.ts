import { defineWorkersConfig } from "@cloudflare/vitest-pool-workers/config";

export default defineWorkersConfig({
  test: {
    poolOptions: {
      workers: {
        isolatedStorage: false,
        wrangler: { configPath: "./wrangler.jsonc" },
        miniflare: {
          bindings: {
            ENVIRONMENT: "test",
            ALLOWED_ORIGINS:
              "http://localhost:5173,http://localhost:5174,http://localhost:5175",
            DEFAULT_BATCH_SIZE: "10000",
            HAGGLE_GATEWAY_SECRET: "changeme",
            HAGGLE_MERCHANT_AGREEMENT_KEYS: JSON.stringify([
              {
                key: "lh_test_merchant_agreement_key",
                organisation_id: "org_test",
              },
            ]),
          },
          workers: [
            {
              name: "lets-haggle-auth-service-worker",
              modules: [
                {
                  path: "index.js",
                  type: "ESModule",
                  contents: `
                    export default {
                      async fetch(request) {
                        const { token } = await request.json();
                        if (token && token.includes("SUCCESS")) {
                          return Response.json({
                            user: {
                              user_id: "test-user-123",
                              email: "test@example.com",
                              phone_number: null,
                              first_name: "Test",
                              last_name: "User",
                              name: "Test User",
                              organisation_id: "org_test",
                              organisation_role: "org:admin"
                            }
                          });
                        }
                        return Response.json({ message: "Unauthorised" }, { status: 401 });
                      }
                    }
                  `,
                },
              ],
              compatibilityDate: "2026-06-05",
            },
          ],
        },
      },
    },
  },
});
