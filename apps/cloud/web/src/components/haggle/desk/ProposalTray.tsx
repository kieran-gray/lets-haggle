import type { HaggleProposal } from "@/lib/api";
import { formatHaggleMoney } from "./money";

export default function ProposalTray({
  label,
  proposal,
  accent,
}: {
  label: string;
  proposal?: HaggleProposal;
  accent: "primary" | "warning";
}) {
  return (
    <section
      className={`min-w-0 p-5 ${accent === "primary" ? "bg-primary/5" : "bg-warning/5"}`}
    >
      <div className="border-base-300 flex items-center justify-between gap-3 border-b pb-3 text-[10px] font-semibold tracking-[0.12em] uppercase">
        <span>{label}</span>
        <span className="opacity-45">
          {proposal ? `v${proposal.proposal_version}` : "No proposal"}
        </span>
      </div>
      {proposal ? (
        <>
          <p className="my-4 font-mono text-2xl font-semibold tracking-tight tabular-nums">
            {formatHaggleMoney(proposal.total, proposal.currency)}
          </p>
          <div>
            {proposal.items.map((item) => (
              <div
                key={item.item_id}
                className="border-base-300/70 flex justify-between gap-4 border-t py-2 text-xs"
              >
                <span className="truncate">{item.name}</span>
                <span className="shrink-0 font-mono tabular-nums">
                  {item.quantity} ×{" "}
                  {formatHaggleMoney(item.unit_amount, proposal.currency)}
                </span>
              </div>
            ))}
          </div>
          {proposal.note && (
            <p className="border-base-300 text-base-content/60 mt-3 border-t pt-3 text-xs leading-5 text-pretty">
              “{proposal.note}”
            </p>
          )}
        </>
      ) : (
        <p className="text-base-content/45 py-8 text-xs">
          This side will fill when a complete proposal is sent.
        </p>
      )}
    </section>
  );
}
