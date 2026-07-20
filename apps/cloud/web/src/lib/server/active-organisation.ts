import { clerkClient } from "@clerk/astro/server";
import type { APIContext } from "astro";
import { api, type ActiveOrg } from "@/lib/api";

export async function activeOrganisation(
  context: APIContext,
): Promise<ActiveOrg> {
  const org = await api.organisations.active(context.locals.auth());
  if (org.name) return org;

  try {
    const organisation = await clerkClient(
      context,
    ).organizations.getOrganization({ organizationId: org.id });
    return { ...org, name: organisation.name };
  } catch {
    return org;
  }
}
