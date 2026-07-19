/**
 * Single source of truth for the security headers applied to SSR (Worker)
 * responses, set in `src/middleware.ts`.
 *
 * Static-asset responses bypass the
 * Worker and are served by Cloudflare's assets layer, which applies
 * `public/_headers` instead. Keep the values in this file and `public/_headers`
 * in sync: the asset layer never sees this module, and middleware never sees
 * asset requests.
 */

const CONTENT_SECURITY_POLICY = [
  "default-src 'self'",
  "base-uri 'self'",
  "frame-ancestors 'none'",
  "object-src 'none'",
  "form-action 'self'",
  "upgrade-insecure-requests",
  "img-src 'self' data: blob: https:",
  "font-src 'self' data: https://fonts.gstatic.com",
  "style-src 'self' 'unsafe-inline' https://fonts.googleapis.com",
  "script-src 'self' 'unsafe-inline' https://clerk.lets-haggle.com https://*.clerk.accounts.dev https://challenges.cloudflare.com",
  "connect-src 'self' https://clerk.lets-haggle.com https://*.clerk.accounts.dev https://clerk-telemetry.com https://api.nango.dev wss://api.nango.dev wss://app.lets-haggle.com",
  "frame-src 'self' https://*.clerk.accounts.dev https://challenges.cloudflare.com https://connect.nango.dev",
  "worker-src 'self' blob:",
  "manifest-src 'self'",
].join("; ");

export const SECURITY_HEADERS: Record<string, string> = {
  "Content-Security-Policy": CONTENT_SECURITY_POLICY,
  "Strict-Transport-Security": "max-age=31536000; includeSubDomains; preload",
  "X-Frame-Options": "DENY",
  "X-Content-Type-Options": "nosniff",
  "Referrer-Policy": "strict-origin-when-cross-origin",
  "Permissions-Policy":
    "accelerometer=(), ambient-light-sensor=(), autoplay=(), bluetooth=(), camera=(), clipboard-read=(), clipboard-write=(self), display-capture=(), geolocation=(), gyroscope=(), magnetometer=(), microphone=(), midi=(), payment=(), usb=(), xr-spatial-tracking=()",
  "Cross-Origin-Opener-Policy": "same-origin-allow-popups",
  "Cross-Origin-Resource-Policy": "same-origin",
};
