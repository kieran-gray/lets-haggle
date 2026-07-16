export interface BackendContext {
  backend: Env["BACKEND"];
  token: string;
  orgId: string;
  publicUrl?: string;
}

export function backendOrigin(publicUrl?: string): Record<string, string> {
  return publicUrl ? { Origin: publicUrl } : {};
}

export function backendHeaders(
  token: string,
  publicUrl?: string,
): Record<string, string> {
  return {
    "Content-Type": "application/json",
    Authorization: `Bearer ${token}`,
    ...backendOrigin(publicUrl),
  };
}
