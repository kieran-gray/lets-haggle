import { bootstrap, createSession } from "./server/entry";
import { resumePage, resumeSession } from "./server/resume";
import { sessionRequest, sessionWebSocket } from "./server/session";
import type { HaggleEnv } from "./server/env";

export default {
  async fetch(request: Request, env: HaggleEnv): Promise<Response> {
    const url = new URL(request.url);
    const resumeMatch = url.pathname.match(/^\/resume\/([^/]+)(\/confirm)?$/);
    if (resumeMatch) {
      let sessionId: string;
      try {
        sessionId = decodeURIComponent(resumeMatch[1]);
      } catch {
        return new Response("Return link is not valid", { status: 400 });
      }
      return resumeMatch[2]
        ? resumeSession(request, env, sessionId)
        : resumePage(request, env, sessionId);
    }

    if (url.pathname === "/v1/embed/bootstrap") return bootstrap(request, env);
    if (url.pathname === "/v1/haggles") return createSession(request, env);

    const match = url.pathname.match(
      /^\/v1\/haggles\/([^/]+)\/(query|command|connect)$/,
    );
    if (match) {
      let sessionId: string;
      try {
        sessionId = decodeURIComponent(match[1]);
      } catch {
        return new Response("Haggle address is not valid", { status: 400 });
      }
      if (match[2] === "connect")
        return sessionWebSocket(request, env, sessionId);
      return sessionRequest(
        request,
        env,
        sessionId,
        match[2] as "query" | "command",
      );
    }

    return new Response("Not found", { status: 404 });
  },
};
