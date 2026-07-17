import { clerkMiddleware, createRouteMatcher } from "@clerk/astro/server";
import { env } from "cloudflare:workers";
import { defineMiddleware, sequence } from "astro:middleware";
import { runSpecServer } from "@/lib/api";
import { stripeConnectionSpecs } from "@/lib/api/descriptors";
import { routes } from "@/lib/routes";
import { SECURITY_HEADERS } from "@/lib/security-headers";
import { completedInitialStripeSetup } from "@/lib/stripe/readiness";

const securityHeaders = defineMiddleware(async (_context, next) => {
  const response = await next();

  // Only HTML documents need these headers (CSP applies to document contexts).
  // Skipping everything else also avoids touching responses with immutable
  // headers, such as the /api/realtime WebSocket upgrade (101) and redirects.
  const contentType = response.headers.get("content-type");
  if (!contentType || !contentType.includes("text/html")) {
    return response;
  }

  try {
    for (const [name, value] of Object.entries(SECURITY_HEADERS)) {
      response.headers.set(name, value);
    }
    return response;
  } catch {
    const headers = new Headers(response.headers);
    for (const [name, value] of Object.entries(SECURITY_HEADERS)) {
      headers.set(name, value);
    }
    return new Response(response.body, {
      status: response.status,
      statusText: response.statusText,
      headers,
    });
  }
});

const isPublicRoute = createRouteMatcher(["/sign-in(.*)", "/sign-up(.*)"]);
const isOnboardingRoute = createRouteMatcher(["/onboarding(.*)"]);
const isNangoWebhook = createRouteMatcher(["/api/v1/stripe/nango/webhook"]);

const SAFE_METHODS = new Set(["GET", "HEAD", "OPTIONS"]);
const LOCAL_DEMO = import.meta.env.PUBLIC_LH_DEMO === "true";

const sameOriginApi = defineMiddleware(async (context, next) => {
  const { request } = context;
  const url = new URL(request.url);

  if (!url.pathname.startsWith("/api/")) return next();
  if (SAFE_METHODS.has(request.method)) return next();
  if (isPublicRoute(request)) return next();
  if (isNangoWebhook(request)) return next();

  const secFetchSite = request.headers.get("sec-fetch-site");
  if (secFetchSite !== null && secFetchSite !== "same-origin") {
    return new Response("Cross-origin request blocked", { status: 403 });
  }

  const origin = request.headers.get("origin");
  if (origin !== null && origin !== url.origin) {
    return new Response("Cross-origin request blocked", { status: 403 });
  }

  return next();
});

const clerk = clerkMiddleware((auth, context) => {
  const { userId, orgId, redirectToSignIn } = auth();

  if (isPublicRoute(context.request)) return;
  if (isNangoWebhook(context.request)) return;
  if (!userId) return redirectToSignIn();
  if (!orgId && !isOnboardingRoute(context.request)) {
    return context.redirect(routes.onboarding);
  }
});

const demoOwner = defineMiddleware(async (context, next) => {
  const scenario =
    context.cookies.get("lh-demo-scenario")?.value === "setup"
      ? "setup"
      : "ready";
  const organisationId =
    scenario === "setup" ? "org_demo_setup" : "org_demo_northline";
  const token = scenario === "setup" ? "demo-setup-token" : "demo-ready-token";
  const auth = {
    userId: "user_demo_owner",
    orgId: organisationId,
    orgName:
      scenario === "setup" ? "Northline Studio Setup" : "Northline Studio",
    orgSlug: organisationId,
    orgRole: "org:admin",
    sessionId: `session_demo_${scenario}`,
    getToken: async () => token,
    has: () => true,
    redirectToSignIn: () => context.redirect(routes.home),
  };
  Object.assign(context.locals, { auth: () => auth });
  return next();
});

const stripeSetupRouting = defineMiddleware(async (context, next) => {
  const { request } = context;
  const path = new URL(request.url).pathname;
  const productPage =
    path === routes.home ||
    path === routes.haggles ||
    path.startsWith(`${routes.haggles}/`) ||
    path === routes.offers ||
    path.startsWith(`${routes.offers}/`) ||
    path === routes.settings ||
    path.startsWith(`${routes.settings}/`);

  if (!productPage || !SAFE_METHODS.has(request.method)) return next();

  const auth = context.locals.auth();
  if (!auth.userId || !auth.orgId) return next();
  const token = await auth.getToken();
  if (!token) return next();

  try {
    const connections = await runSpecServer(
      {
        backend: env.BACKEND,
        token,
        orgId: auth.orgId,
        publicUrl: env.PUBLIC_URL,
      },
      stripeConnectionSpecs.list(),
    );
    if (path !== routes.home && !completedInitialStripeSetup(connections)) {
      return context.redirect(routes.home);
    }
  } catch {
    return next();
  }

  return next();
});

export const onRequest = sequence(
  securityHeaders,
  sameOriginApi,
  LOCAL_DEMO ? demoOwner : clerk,
  stripeSetupRouting,
);
