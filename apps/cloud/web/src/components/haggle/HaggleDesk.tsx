import { useEffect, useMemo, useState } from "react";
import { useQuery, useQueryClient } from "@tanstack/react-query";
import type { ActiveOrg, OwnerHaggle } from "@/lib/api";
import { haggleClientCommand } from "@/lib/api/client";
import { haggleQueries } from "@/lib/query/queries";
import { toast } from "@/lib/toast/store";
import ProposalTray from "./desk/ProposalTray";
import {
  constrainUnitAmount,
  draftDiffersFromProposal,
  draftFor,
  type HaggleDraft,
} from "./desk/draft";
import { formatHaggleMoney } from "./desk/money";

export default function HaggleDesk({
  org,
  sessionId,
  demoMode = false,
}: {
  org: ActiveOrg;
  sessionId: string;
  demoMode?: boolean;
}) {
  const options = useMemo(
    () => haggleQueries.detail(org, sessionId),
    [org, sessionId],
  );
  const query = useQuery(options);
  const queryClient = useQueryClient();
  const [draft, setDraft] = useState<HaggleDraft>([]);
  const [draftProposalVersion, setDraftProposalVersion] = useState<
    number | null
  >(null);
  const [working, setWorking] = useState(false);
  const session = query.data;

  useEffect(() => {
    if (session) {
      setDraft(draftFor(session));
      setDraftProposalVersion(session.current_proposal.proposal_version);
    }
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
  const draftTotal = useMemo(
    () =>
      draft.reduce(
        (total, item) =>
          total + (item.included ? item.quantity * item.unit_amount : 0),
        0,
      ),
    [draft],
  );
  const draftChanged = useMemo(
    () =>
      session &&
      draftProposalVersion === session.current_proposal.proposal_version
        ? draftDiffersFromProposal(draft, session.current_proposal)
        : false,
    [draft, draftProposalVersion, session],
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
        <div className="border-base-300 bg-base-100 flex flex-wrap items-center justify-between gap-3 border-t px-5 py-4">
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
          <p className="font-mono text-sm font-semibold tabular-nums">
            {formatHaggleMoney(
              session.current_proposal.total,
              session.current_proposal.currency,
            )}
          </p>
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
              Your counteroffer
            </p>
            <h2 className="mt-2 text-sm font-semibold">
              Send one complete package you are ready to accept
            </h2>
          </div>
          <div className="border-base-300 border-y">
            {draft.map((item, index) => (
              <div
                key={item.item_id}
                className="border-base-300 grid gap-3 border-b py-3 last:border-b-0 sm:grid-cols-[2rem_minmax(0,1fr)_7rem_12rem] sm:items-start"
              >
                <input
                  type="checkbox"
                  className="checkbox checkbox-sm checkbox-primary sm:mt-7"
                  checked={item.included}
                  disabled={item.required}
                  aria-label={`Include ${item.name}`}
                  onChange={(event) =>
                    setDraft((current) =>
                      current.map((candidate, candidateIndex) =>
                        candidateIndex === index
                          ? {
                              ...candidate,
                              included: event.target.checked,
                              quantity: event.target.checked
                                ? Math.max(
                                    candidate.minimum_quantity,
                                    candidate.quantity,
                                  )
                                : candidate.quantity,
                            }
                          : candidate,
                      ),
                    )
                  }
                />
                <div className="sm:pt-6">
                  <p className="text-xs font-medium">{item.name}</p>
                  <p className="text-base-content/40 mt-1 text-[10px] uppercase">
                    {item.required ? "Required" : "Optional"}
                  </p>
                </div>
                <label>
                  <span className="text-base-content/55 block text-[10px] tracking-[0.1em] uppercase">
                    Quantity
                  </span>
                  <input
                    type="number"
                    min={item.minimum_quantity}
                    max={item.maximum_quantity}
                    step="1"
                    className="input input-bordered input-sm bg-base-200/60 mt-1 w-full font-mono disabled:cursor-not-allowed disabled:opacity-45"
                    value={item.quantity}
                    disabled={
                      !item.included ||
                      item.minimum_quantity === item.maximum_quantity
                    }
                    onChange={(event) =>
                      setDraft((current) =>
                        current.map((candidate, candidateIndex) =>
                          candidateIndex === index
                            ? {
                                ...candidate,
                                quantity: Math.min(
                                  candidate.maximum_quantity,
                                  Math.max(
                                    candidate.minimum_quantity,
                                    Number(event.target.value) ||
                                      candidate.minimum_quantity,
                                  ),
                                ),
                              }
                            : candidate,
                        ),
                      )
                    }
                  />
                </label>
                <div>
                  <label htmlFor={`owner-unit-amount-${index}`}>
                    <span className="text-base-content/55 block text-[10px] tracking-[0.1em] uppercase">
                      Unit price ·{" "}
                      {formatHaggleMoney(
                        item.unit_amount_increment,
                        session.current_proposal.currency,
                      )}{" "}
                      steps
                    </span>
                    <input
                      id={`owner-unit-amount-${index}`}
                      type="number"
                      min={(item.minimum_unit_amount / 100).toFixed(2)}
                      max={(item.maximum_unit_amount / 100).toFixed(2)}
                      step={(item.unit_amount_increment / 100).toFixed(2)}
                      className="input input-bordered input-sm bg-base-200/60 mt-1 w-full font-mono disabled:cursor-not-allowed disabled:opacity-45"
                      value={(item.unit_amount / 100).toFixed(2)}
                      disabled={
                        !item.included ||
                        item.minimum_unit_amount === item.maximum_unit_amount
                      }
                      onChange={(event) =>
                        setDraft((current) =>
                          current.map((candidate, candidateIndex) =>
                            candidateIndex === index
                              ? {
                                  ...candidate,
                                  unit_amount: Math.min(
                                    candidate.maximum_unit_amount,
                                    Math.max(
                                      candidate.minimum_unit_amount,
                                      Math.round(
                                        (Number(event.target.value) || 0) * 100,
                                      ),
                                    ),
                                  ),
                                }
                              : candidate,
                          ),
                        )
                      }
                      onBlur={() =>
                        setDraft((current) =>
                          current.map((candidate, candidateIndex) =>
                            candidateIndex === index
                              ? {
                                  ...candidate,
                                  unit_amount: constrainUnitAmount(
                                    candidate.unit_amount,
                                    candidate.minimum_unit_amount,
                                    candidate.maximum_unit_amount,
                                    candidate.unit_amount_increment,
                                  ),
                                }
                              : candidate,
                          ),
                        )
                      }
                    />
                  </label>
                  <div className="mt-1 flex min-h-4 items-center justify-between gap-2">
                    <span className="text-base-content/45 truncate text-[10px]">
                      Started at{" "}
                      {formatHaggleMoney(
                        item.starting_unit_amount,
                        session.current_proposal.currency,
                      )}
                    </span>
                    {item.included &&
                      item.unit_amount !== item.starting_unit_amount && (
                        <button
                          type="button"
                          className="text-primary focus-visible:outline-primary cursor-pointer text-[10px] font-semibold hover:underline focus-visible:outline-2 focus-visible:outline-offset-2"
                          aria-label={`Reset ${item.name} unit price to ${formatHaggleMoney(
                            item.starting_unit_amount,
                            session.current_proposal.currency,
                          )}`}
                          onClick={() =>
                            setDraft((current) =>
                              current.map((candidate, candidateIndex) =>
                                candidateIndex === index
                                  ? {
                                      ...candidate,
                                      unit_amount:
                                        candidate.starting_unit_amount,
                                    }
                                  : candidate,
                              ),
                            )
                          }
                        >
                          Reset
                        </button>
                      )}
                  </div>
                </div>
              </div>
            ))}
          </div>
          <div className="mt-4 flex flex-col gap-4 sm:flex-row sm:items-end sm:justify-between">
            <div>
              <p className="text-base-content/45 text-[10px] tracking-[0.12em] uppercase">
                Complete offer
              </p>
              <p className="mt-1 font-mono text-2xl font-semibold tracking-tight tabular-nums">
                {formatHaggleMoney(
                  draftTotal,
                  session.current_proposal.currency,
                )}
              </p>
            </div>
            <div className="flex flex-col-reverse gap-2 sm:flex-row">
              {session.allowed_actions.accept_proposal && (
                <button
                  type="button"
                  className={`btn btn-sm ${
                    draftChanged ? "btn-ghost" : "btn-primary min-w-56"
                  }`}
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
                  Accept customer offer
                </button>
              )}
              {draftChanged && (
                <button
                  type="button"
                  className="btn btn-primary btn-sm min-w-56"
                  disabled={working}
                  onClick={() => {
                    const constrainedDraft = draft.map((item) => ({
                      ...item,
                      unit_amount: constrainUnitAmount(
                        item.unit_amount,
                        item.minimum_unit_amount,
                        item.maximum_unit_amount,
                        item.unit_amount_increment,
                      ),
                    }));
                    setDraft(constrainedDraft);
                    if (
                      !draftDiffersFromProposal(
                        constrainedDraft,
                        session.current_proposal,
                      )
                    )
                      return;
                    void run(
                      "MakeCounterProposal",
                      {
                        based_on_proposal_version:
                          session.current_proposal.proposal_version,
                        proposal: {
                          items: constrainedDraft.map((item) => ({
                            item_id: item.item_id,
                            included: item.included,
                            quantity: item.quantity,
                            unit_amount: item.unit_amount,
                          })),
                          note: null,
                        },
                      },
                      "Counteroffer sent",
                    );
                  }}
                >
                  Offer{" "}
                  {formatHaggleMoney(
                    draftTotal,
                    session.current_proposal.currency,
                  )}
                </button>
              )}
            </div>
          </div>
        </section>
      )}

      {session.allowed_actions.accept_proposal &&
        !session.allowed_actions.make_counterproposal && (
          <div className="flex justify-end">
            <button
              type="button"
              className="btn btn-primary btn-sm min-w-52"
              disabled={working}
              onClick={() =>
                void run(
                  "AcceptProposal",
                  {
                    proposal_version: session.current_proposal.proposal_version,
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
          </div>
        )}

      <details className="border-base-300 bg-base-100 border">
        <summary className="cursor-pointer px-5 py-4 text-xs font-semibold">
          Proposal history · {session.proposal_ledger.length} version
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

      {session.allowed_actions.decline && (
        <details className="text-base-content/50 text-xs">
          <summary className="cursor-pointer py-2">Close this haggle</summary>
          <button
            type="button"
            className="btn btn-ghost btn-sm text-error mt-2"
            disabled={working}
            onClick={() =>
              void run("DeclineHaggleSession", {}, "Haggle closed")
            }
          >
            Decline and close
          </button>
        </details>
      )}

      {demoMode &&
        session.allowed_actions.make_counterproposal &&
        session.current_proposal.proposer === "customer" && (
          <aside className="border-warning/55 bg-base-content text-base-100 pointer-events-none fixed right-5 bottom-5 z-50 w-[min(24rem,calc(100vw-2.5rem))] border p-4 shadow-xl">
            <p className="text-warning text-[10px] font-semibold tracking-[0.14em] uppercase">
              Demo guide · Step 3 of 4
            </p>
            <p className="mt-2 text-xs leading-5">
              Set the retainer to £6,200 and post-production to £3,400, then
              offer £9,600.
            </p>
          </aside>
        )}
    </div>
  );
}
