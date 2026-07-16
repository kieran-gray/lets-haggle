import { useEffect, useMemo, useState } from "react";
import { useQuery, useQueryClient } from "@tanstack/react-query";
import type { ActiveOrg, OwnerHaggle } from "@/lib/api";
import { haggleClientCommand } from "@/lib/api/client";
import { haggleQueries } from "@/lib/query/queries";
import { toast } from "@/lib/toast/store";
import ProposalTray from "./desk/ProposalTray";
import { formatHaggleMoney } from "./desk/money";

type Draft = Array<{
  item_id: string;
  name: string;
  included: boolean;
  quantity: number;
  unit_amount: number;
  required: boolean;
}>;

function draftFor(session: OwnerHaggle): Draft {
  const current = new Map(
    session.current_proposal.items.map((item) => [item.item_id, item]),
  );
  return session.offer_items.map((item) => ({
    item_id: item.item_id,
    name: item.name,
    included: current.has(item.item_id),
    quantity: current.get(item.item_id)?.quantity ?? item.quantity,
    unit_amount: current.get(item.item_id)?.unit_amount ?? item.unit_amount,
    required: item.required,
  }));
}

export default function HaggleDesk({
  org,
  sessionId,
}: {
  org: ActiveOrg;
  sessionId: string;
}) {
  const options = useMemo(
    () => haggleQueries.detail(org, sessionId),
    [org, sessionId],
  );
  const query = useQuery(options);
  const queryClient = useQueryClient();
  const [draft, setDraft] = useState<Draft>([]);
  const [working, setWorking] = useState(false);
  const session = query.data;

  useEffect(() => {
    if (session) setDraft(draftFor(session));
  }, [session]);

  useEffect(() => {
    const scheme = window.location.protocol === "https:" ? "wss:" : "ws:";
    let socket: WebSocket | null = null;
    let timer: number | undefined;
    let active = true;
    const connect = () => {
      if (!active) return;
      socket = new WebSocket(
        `${scheme}//${window.location.host}/api/realtime-session/${encodeURIComponent(sessionId)}`,
      );
      socket.addEventListener("message", (event) => {
        try {
          const message = JSON.parse(String(event.data)) as {
            type?: string;
            data?: OwnerHaggle;
          };
          if (message.type === "snapshot" && message.data)
            queryClient.setQueryData(options.queryKey, message.data);
        } catch {
          return;
        }
      });
      socket.addEventListener("close", () => {
        if (active) timer = window.setTimeout(connect, 900);
      });
    };
    connect();
    return () => {
      active = false;
      if (timer) window.clearTimeout(timer);
      socket?.close();
    };
  }, [options.queryKey, queryClient, sessionId]);

  const ownerProposal = useMemo(
    () =>
      session
        ? [...session.proposal_ledger]
            .reverse()
            .find((proposal) => proposal.proposer === "owner")
        : undefined,
    [session],
  );
  const customerProposal = useMemo(
    () =>
      session
        ? [...session.proposal_ledger]
            .reverse()
            .find((proposal) => proposal.proposer === "customer")
        : undefined,
    [session],
  );

  const run = async (
    type: "MakeCounterProposal" | "AcceptProposal" | "DeclineHaggleSession",
    payload: Record<string, unknown>,
    success: string,
  ) => {
    if (!session || working) return;
    setWorking(true);
    try {
      const updated = await haggleClientCommand<OwnerHaggle>(org.id, type, {
        session_id: session.session_id,
        command_id: crypto.randomUUID(),
        expected_session_version: session.session_version,
        ...payload,
      });
      queryClient.setQueryData(options.queryKey, updated);
      toast.success(success);
    } catch (reason) {
      toast.error(
        reason instanceof Error
          ? reason.message
          : "Reload the current proposal and try once more",
      );
      void query.refetch();
    } finally {
      setWorking(false);
    }
  };

  if (query.isPending)
    return (
      <div className="grid min-h-64 place-items-center">
        <span className="loading loading-spinner loading-lg text-base-content/30" />
      </div>
    );
  if (query.isError || !session)
    return (
      <section className="border-base-300 bg-base-100 grid min-h-64 place-items-center border p-8 text-center">
        <div>
          <h2 className="text-sm font-semibold">Reconnect to this haggle</h2>
          <p className="text-base-content/55 mt-2 text-xs">
            The exact live proposal is not in reach from this request.
          </p>
          <button
            type="button"
            className="btn btn-outline btn-sm mt-5"
            onClick={() => void query.refetch()}
          >
            Try again
          </button>
        </div>
      </section>
    );

  return (
    <div className="space-y-5">
      <section className="border-base-300 bg-base-100 border">
        <div className="grid md:grid-cols-[minmax(0,1fr)_3.5rem_minmax(0,1fr)]">
          <ProposalTray
            label={
              session.current_proposal.proposer === "owner"
                ? "Current offer"
                : "Your previous offer"
            }
            proposal={ownerProposal}
            accent="primary"
          />
          <div className="bg-base-content text-base-100 grid grid-rows-[1fr_auto_1fr] place-items-center">
            <span className="bg-base-100/30 h-full w-px" />
            <span className="border-base-100/40 grid size-8 place-items-center rounded-full border font-mono text-xs">
              {session.lifecycle === "agreed" ? "✓" : "↔"}
            </span>
            <span className="bg-base-100/30 h-full w-px" />
          </div>
          <ProposalTray
            label={
              session.current_proposal.proposer === "customer"
                ? "Current offer"
                : "Customer's previous offer"
            }
            proposal={customerProposal}
            accent="warning"
          />
        </div>
        <div className="border-base-300 bg-base-100 sticky bottom-0 z-10 flex flex-wrap items-center justify-between gap-3 border-t px-5 py-4 md:static">
          <div>
            <p className="text-xs font-semibold">
              {session.lifecycle === "active"
                ? session.turn === "owner"
                  ? "Your turn"
                  : "Waiting for the customer"
                : `Haggle ${session.lifecycle}`}
            </p>
            <p className="text-base-content/45 mt-1 text-[11px]">
              {session.customer_contact_display} · Customer supplied, not
              verified
            </p>
          </div>
          <div className="flex flex-wrap gap-2">
            {session.allowed_actions.decline && (
              <button
                type="button"
                className="btn btn-ghost btn-sm text-error"
                disabled={working}
                onClick={() =>
                  void run("DeclineHaggleSession", {}, "Haggle closed")
                }
              >
                Decline
              </button>
            )}
            {session.allowed_actions.accept_proposal && (
              <button
                type="button"
                className="btn btn-primary btn-sm"
                disabled={working}
                onClick={() =>
                  void run(
                    "AcceptProposal",
                    {
                      proposal_version:
                        session.current_proposal.proposal_version,
                      terms_hash: session.current_proposal.terms_hash,
                    },
                    "Exact proposal accepted",
                  )
                }
              >
                Accept offer ·{" "}
                {formatHaggleMoney(
                  session.current_proposal.total,
                  session.current_proposal.currency,
                )}
              </button>
            )}
          </div>
        </div>
      </section>

      {session.lifecycle === "agreed" && session.agreement && (
        <section className="border-success/30 bg-success/5 border">
          <div className="grid gap-5 p-5 md:grid-cols-[minmax(0,1fr)_auto] md:items-center">
            <div>
              <p className="text-success text-[10px] font-semibold tracking-[0.14em] uppercase">
                Sealed agreement
              </p>
              <div className="mt-2 flex flex-wrap items-baseline gap-x-4 gap-y-1">
                <h2 className="font-mono text-2xl font-semibold tracking-tight tabular-nums">
                  {formatHaggleMoney(
                    session.agreement.proposal.total,
                    session.agreement.proposal.currency,
                  )}
                </h2>
                <span className="text-base-content/45 text-[10px] uppercase">
                  Agreement v{session.agreement.agreement_version}
                </span>
              </div>
              <p className="text-base-content/55 mt-2 max-w-2xl text-xs leading-5">
                {session.checkout?.mode === "merchant_managed"
                  ? "The immutable agreement is ready for your server-side payment flow. Lets Haggle does not track payment."
                  : session.checkout?.status === "ready"
                    ? "Customer Checkout is ready on your connected Stripe account. Your systems own payment events and fulfilment."
                    : session.checkout?.status === "attention"
                      ? "The agreement remains sealed while Checkout configuration needs attention. You can still use the agreement endpoint."
                      : "The accepted package is being prepared on your connected Stripe account."}
              </p>
            </div>
            <div className="md:text-right">
              <span
                className={`inline-flex border px-2 py-1 text-[10px] font-semibold tracking-[0.12em] uppercase ${
                  session.checkout?.status === "attention"
                    ? "border-error/30 text-error"
                    : session.checkout?.status === "ready"
                      ? "border-success/35 text-success"
                      : "border-base-300 text-base-content/55"
                }`}
              >
                {session.checkout?.mode === "merchant_managed"
                  ? "Merchant handoff"
                  : session.checkout?.status === "ready"
                    ? "Checkout ready"
                    : session.checkout?.status === "attention"
                      ? "Checkout attention"
                      : "Preparing Checkout"}
              </span>
              <details className="mt-3 text-left md:text-right">
                <summary className="text-base-content/45 cursor-pointer text-[10px]">
                  Technical details
                </summary>
                <code className="text-base-content/45 mt-2 block max-w-sm text-[10px] break-all">
                  {session.agreement.agreement_id}
                  <br />
                  {session.agreement.terms_hash.slice(0, 24)}
                </code>
              </details>
            </div>
          </div>
        </section>
      )}

      {session.allowed_actions.make_counterproposal && (
        <section className="border-base-300 bg-base-100 border p-5">
          <div className="mb-4">
            <p className="text-primary text-[10px] font-semibold tracking-[0.14em] uppercase">
              Complete counteroffer
            </p>
            <h2 className="mt-2 text-sm font-semibold">
              Replace the current proposal with one exact package
            </h2>
          </div>
          <div className="border-base-300 border-y">
            {draft.map((item, index) => (
              <div
                key={item.item_id}
                className="border-base-300 grid gap-3 border-b py-3 last:border-b-0 sm:grid-cols-[2rem_minmax(0,1fr)_7rem_9rem] sm:items-center"
              >
                <input
                  type="checkbox"
                  className="checkbox checkbox-sm checkbox-primary"
                  checked={item.included}
                  disabled={item.required}
                  aria-label={`Include ${item.name}`}
                  onChange={(event) =>
                    setDraft((current) =>
                      current.map((candidate, candidateIndex) =>
                        candidateIndex === index
                          ? { ...candidate, included: event.target.checked }
                          : candidate,
                      ),
                    )
                  }
                />
                <div>
                  <p className="text-xs font-medium">{item.name}</p>
                  <p className="text-base-content/40 mt-1 text-[10px] uppercase">
                    {item.required ? "Required" : "Optional"}
                  </p>
                </div>
                <label className="text-[10px] tracking-[0.1em] uppercase opacity-55">
                  Quantity
                  <input
                    type="number"
                    min="1"
                    className="input input-bordered input-sm mt-1 w-full font-mono"
                    value={item.quantity}
                    onChange={(event) =>
                      setDraft((current) =>
                        current.map((candidate, candidateIndex) =>
                          candidateIndex === index
                            ? {
                                ...candidate,
                                quantity: Math.max(
                                  1,
                                  Number(event.target.value) || 1,
                                ),
                              }
                            : candidate,
                        ),
                      )
                    }
                  />
                </label>
                <label className="text-[10px] tracking-[0.1em] uppercase opacity-55">
                  Unit amount
                  <input
                    type="number"
                    min="0"
                    step="0.01"
                    className="input input-bordered input-sm mt-1 w-full font-mono"
                    value={(item.unit_amount / 100).toFixed(2)}
                    onChange={(event) =>
                      setDraft((current) =>
                        current.map((candidate, candidateIndex) =>
                          candidateIndex === index
                            ? {
                                ...candidate,
                                unit_amount: Math.max(
                                  0,
                                  Math.round(
                                    (Number(event.target.value) || 0) * 100,
                                  ),
                                ),
                              }
                            : candidate,
                        ),
                      )
                    }
                  />
                </label>
              </div>
            ))}
          </div>
          <div className="mt-4 flex justify-end">
            <button
              type="button"
              className="btn btn-primary btn-sm min-w-52"
              disabled={working}
              onClick={() =>
                void run(
                  "MakeCounterProposal",
                  {
                    based_on_proposal_version:
                      session.current_proposal.proposal_version,
                    proposal: {
                      items: draft.map((item) => ({
                        item_id: item.item_id,
                        included: item.included,
                        quantity: item.quantity,
                        unit_amount: item.unit_amount,
                      })),
                      note: null,
                    },
                  },
                  "Counteroffer sent",
                )
              }
            >
              Send complete counteroffer
            </button>
          </div>
        </section>
      )}

      <details className="border-base-300 bg-base-100 border">
        <summary className="cursor-pointer px-5 py-4 text-xs font-semibold">
          Previous offers · {session.proposal_ledger.length} version
          {session.proposal_ledger.length === 1 ? "" : "s"}
        </summary>
        <ol className="border-base-300 border-t px-5">
          {[...session.proposal_ledger].reverse().map((proposal) => (
            <li
              key={proposal.proposal_version}
              className="border-base-300 flex justify-between gap-4 border-b py-3 text-xs last:border-b-0"
            >
              <span>
                v{proposal.proposal_version} · {proposal.proposer}
              </span>
              <span className="font-mono tabular-nums">
                {formatHaggleMoney(proposal.total, proposal.currency)}
              </span>
            </li>
          ))}
        </ol>
      </details>
    </div>
  );
}
