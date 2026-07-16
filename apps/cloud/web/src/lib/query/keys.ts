const org = (orgId: string) => ["org", orgId] as const;
const offersRoot = (orgId: string) => [...org(orgId), "offers"] as const;
const hagglesRoot = (orgId: string) => [...org(orgId), "haggles"] as const;

export const queryKeys = {
  org,
  offers: {
    root: offersRoot,
    list: (orgId: string) => [...offersRoot(orgId), "list"] as const,
    detail: (orgId: string, offerId: string) =>
      [...offersRoot(orgId), "detail", offerId] as const,
  },
  haggles: {
    root: hagglesRoot,
    list: (orgId: string) => [...hagglesRoot(orgId), "list"] as const,
    detail: (orgId: string, sessionId: string) =>
      [...hagglesRoot(orgId), "detail", sessionId] as const,
  },
} as const;

export type QueryKey = readonly unknown[];
