import type { APIRoute } from "astro";
import { routes } from "@/lib/routes";

const LOCAL_DEMO = import.meta.env.PUBLIC_LH_DEMO === "true";

export const GET: APIRoute = ({ cookies, params, redirect }) => {
  if (!LOCAL_DEMO) return new Response("Not found", { status: 404 });
  const scenario = params.scenario === "setup" ? "setup" : "ready";
  cookies.set("lh-demo-scenario", scenario, {
    httpOnly: true,
    sameSite: "lax",
    path: "/",
  });
  return redirect(scenario === "ready" ? routes.haggles : routes.home);
};
