import type { OwnerHaggleInboxRow } from "@/lib/api";
import { inFilter, type InboxFilter } from "./model";

const filters: Array<[InboxFilter, string]> = [
  ["owner", "Your turn"],
  ["attention", "Needs attention"],
  ["waiting", "Waiting"],
  ["agreed", "Agreed"],
  ["closed", "Closed"],
];

export default function HaggleFilters({
  rows,
  filter,
  onChange,
}: {
  rows: OwnerHaggleInboxRow[];
  filter: InboxFilter;
  onChange: (filter: InboxFilter) => void;
}) {
  const visibleFilters = filters.filter(
    ([value]) => value === filter || rows.some((row) => inFilter(row, value)),
  );

  return (
    <div className="flex flex-wrap gap-1" aria-label="Filter haggles">
      {visibleFilters.map(([value, label]) => {
        const count = rows.filter((row) => inFilter(row, value)).length;
        return (
          <button
            key={value}
            type="button"
            className={`btn btn-sm ${filter === value ? "btn-primary" : "btn-ghost"}`}
            aria-pressed={filter === value}
            onClick={() => onChange(value)}
          >
            {label}
            <span className="font-mono text-[10px] opacity-60">{count}</span>
          </button>
        );
      })}
    </div>
  );
}
