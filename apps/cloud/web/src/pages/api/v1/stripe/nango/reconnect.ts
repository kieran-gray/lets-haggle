import type { APIContext } from "astro";
import { proxyAuthenticatedStripeNango } from "@/lib/server/stripe-nango";

export function POST(context: APIContext) {
  return proxyAuthenticatedStripeNango(context, "reconnect");
}
