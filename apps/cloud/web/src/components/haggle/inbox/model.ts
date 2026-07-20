import type { OwnerHaggleInboxRow } from "@/lib/api";

export type InboxFilter =
  | "owner"
  | "attention"
  | "waiting"
  | "agreed"
  | "closed";

export function inFilter(row: OwnerHaggleInboxRow, filter: InboxFilter) {
  if (filter === "owner")
    return (
      row.lifecycle === "active" && row.turn === "owner" && row.initialized
    );
  if (filter === "attention") return !row.initialized;
  if (filter === "waiting")
    return row.lifecycle === "active" && row.turn !== "owner";
  if (filter === "agreed") return row.lifecycle === "agreed";
  return row.lifecycle === "declined" || row.lifecycle === "expired";
}
