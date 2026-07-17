const org = (orgId: string) => ["org", orgId] as const;
const offersRoot = (orgId: string) => [...org(orgId), "offers"] as const;
const hagglesRoot = (orgId: string) => [...org(orgId), "haggles"] as const;
const stripeConnectionsRoot = (orgId: string) =>
  [...org(orgId), "stripe-connections"] as const;

export const queryKeys = {
  org,
  offers: {
    root: offersRoot,
    list: (orgId: string) => [...offersRoot(orgId), "list"] as const,
    detail: (orgId: string, offerId: string) =>
      [...offersRoot(orgId), "detail", offerId] as const,
    workbench: (orgId: string, offerId?: string) =>
      [...offersRoot(orgId), "workbench", offerId ?? "new"] as const,
  },
  haggles: {
    root: hagglesRoot,
    list: (orgId: string) => [...hagglesRoot(orgId), "list"] as const,
    detail: (orgId: string, sessionId: string) =>
      [...hagglesRoot(orgId), "detail", sessionId] as const,
  },
  stripeConnections: {
    root: stripeConnectionsRoot,
    list: (orgId: string) => [...stripeConnectionsRoot(orgId), "list"] as const,
  },
} as const;

export type QueryKey = readonly unknown[];
