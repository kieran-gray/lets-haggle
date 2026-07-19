import type { OwnerHaggleInboxRow } from "@/lib/api";
import { routes } from "@/lib/routes";

function money(amount: number, currency: string) {
  return new Intl.NumberFormat(undefined, {
    style: "currency",
    currency: currency.toUpperCase(),
  }).format(amount / 100);
}

function turnLabel(row: OwnerHaggleInboxRow) {
  if (row.lifecycle !== "active") return row.lifecycle;
  return row.turn === "owner" ? "Your turn" : "Waiting";
}

function tone(row: OwnerHaggleInboxRow) {
  if (row.lifecycle === "agreed")
    return "border-success/35 bg-success/10 text-success";
  if (row.turn === "owner")
    return "border-warning/35 bg-warning/10 text-warning";
  return "border-base-300 bg-base-200 text-base-content/55";
}

function age(iso: string) {
  const minutes = Math.max(
    0,
    Math.floor((Date.now() - new Date(iso).getTime()) / 60_000),
  );
  if (minutes < 1) return "Just now";
  if (minutes < 60) return `${minutes} min ago`;
  const hours = Math.floor(minutes / 60);
  if (hours < 24) return `${hours} hr ago`;
  return `${Math.floor(hours / 24)} d ago`;
}

export default function HaggleRow({ row }: { row: OwnerHaggleInboxRow }) {
  return (
    <a
      href={routes.haggle(row.session_id)}
      className="border-base-300 bg-base-100 hover:border-primary/50 grid gap-4 border p-5 transition-[border-color,transform] duration-150 active:scale-[0.995] sm:grid-cols-[minmax(0,1fr)_auto] sm:items-center"
    >
      <div className="min-w-0">
        <div className="flex flex-wrap items-center gap-3">
          <h2 className="truncate text-sm font-semibold">{row.offer_name}</h2>
          <span
            className={`rounded-field border px-2 py-1 text-[10px] font-semibold tracking-[0.1em] uppercase ${tone(row)}`}
          >
            {turnLabel(row)}
          </span>
        </div>
        <p className="text-base-content/50 mt-2 text-xs">
          {row.customer_contact_display} · Unverified contact
        </p>
      </div>
      <div className="sm:text-right">
        <p className="font-mono text-lg font-semibold tracking-tight tabular-nums">
          {money(row.total, row.currency)}
        </p>
        <p className="text-base-content/45 mt-1 text-[10px] tracking-[0.12em] uppercase">
          v{row.proposal_version} · {age(row.last_activity_at)}
        </p>
        <p className="text-primary mt-3 text-xs font-semibold">
          {row.turn === "owner" ? "Review counteroffer" : "Open haggle"} →
        </p>
      </div>
    </a>
  );
}
