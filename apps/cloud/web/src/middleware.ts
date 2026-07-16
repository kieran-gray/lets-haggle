import { clerkMiddleware, createRouteMatcher } from "@clerk/astro/server";
import { defineMiddleware, sequence } from "astro:middleware";
import { routes } from "@/lib/routes";
import { SECURITY_HEADERS } from "@/lib/security-headers";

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

const isPublicRoute = createRouteMatcher([
  "/sign-in(.*)",
  "/sign-up(.*)",
]);
const isOnboardingRoute = createRouteMatcher(["/onboarding(.*)"]);

const SAFE_METHODS = new Set(["GET", "HEAD", "OPTIONS"]);

const sameOriginApi = defineMiddleware(async (context, next) => {
  const { request } = context;
  const url = new URL(request.url);

  if (!url.pathname.startsWith("/api/")) return next();
  if (SAFE_METHODS.has(request.method)) return next();
  if (isPublicRoute(request)) return next();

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
  if (!userId) return redirectToSignIn();
  if (!orgId && !isOnboardingRoute(context.request)) {
    return context.redirect(routes.onboarding);
  }
});

export const onRequest = sequence(securityHeaders, sameOriginApi, clerk);
