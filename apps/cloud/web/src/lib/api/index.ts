import type { ActiveOrg, AuthLike } from "./types";

export * from "./types";
export type { BackendContext } from "./backend";
export { backendHeaders, backendOrigin, runSpecServer } from "./backend";

export const api = {
  organisations: {
    async active(auth: AuthLike): Promise<ActiveOrg> {
      const orgId = auth.orgId ?? auth.userId ?? "anonymous";
      return {
        id: orgId,
        name: auth.orgName ?? "",
        slug: auth.orgSlug ?? orgId,
        role: auth.orgRole ?? null,
        capabilities: [],
      };
    },
  },
};
