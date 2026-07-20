export interface PublicOfferItem {
  item_id: string;
  name: string;
  description?: string;
  unit_amount: number;
  quantity: number;
  required: boolean;
  customer_can_remove: boolean;
  customer_can_change_quantity: boolean;
  customer_can_suggest_unit_amount: boolean;
}

export interface PublicOffer {
  offer_id: string;
  config_version: number;
  name: string;
  merchant_display_name: string;
  currency: string;
  billing_mode: "one_time" | "subscription";
  billing_interval?: "month" | "year";
  checkout_mode: "stripe_hosted" | "merchant_managed";
  items: PublicOfferItem[];
  baseline_total: number;
  terms_version: string;
  terms_url: string;
  response_expectation_hours: number;
}

export type ParticipantRole = "customer" | "owner";
export type HaggleLifecycle = "active" | "agreed" | "declined" | "expired";

export interface ProposalItem {
  item_id: string;
  name: string;
  description?: string;
  quantity: number;
  unit_amount: number;
  required: boolean;
}

export interface Proposal {
  proposal_version: number;
  proposer: ParticipantRole;
  currency: string;
  items: ProposalItem[];
  total: number;
  note?: string;
  terms_version: string;
  terms_hash: string;
  created_at: string;
}

export interface CustomerSession {
  session_id: string;
  session_version: number;
  merchant_display_name: string;
  offer_name: string;
  customer_contact_display: string;
  contact_address_status: "unverified";
  lifecycle: HaggleLifecycle;
  turn?: ParticipantRole;
  current_proposal: Proposal;
  offer_items: PublicOfferItem[];
  proposal_ledger: Proposal[];
  editable_constraints: EditableItemConstraint[];
  allowed_actions: {
    make_counterproposal: boolean;
    accept_proposal: boolean;
    decline: boolean;
    close: boolean;
  };
  agreement?: {
    agreement_id: string;
    proposal: Proposal;
    accepted_by: ParticipantRole;
    accepted_at: string;
    terms_hash: string;
  };
  checkout?: {
    mode: "stripe_hosted" | "merchant_managed";
    status: "preparing" | "ready" | "attention";
    checkout_url?: string;
    reason_code?: string;
  };
  customer_notification_status: "pending" | "accepted" | "attention";
  session_deadline: string;
  response_expectation_hours: number;
}

export interface EditableItemConstraint {
  item_id: string;
  customer_can_remove: boolean;
  customer_can_change_quantity: boolean;
  customer_can_suggest_unit_amount: boolean;
  unit_amount_increment: number;
}

export interface DraftItem {
  offer: PublicOfferItem;
  included: boolean;
  quantity: number;
  unitAmount: number;
  startingUnitAmount: number;
  unitAmountIncrement: number;
}

interface CommandContext {
  organisation_id: string;
  session_id: string;
  command_id: string;
  expected_session_version: number;
}

export type CustomerCommand =
  | {
      type: "MakeCounterProposal";
      payload: CommandContext & {
        based_on_proposal_version: number;
        proposal: {
          items: Array<{
            item_id: string;
            included: boolean;
            quantity: number;
            unit_amount: number;
          }>;
          note: null;
        };
      };
    }
  | {
      type: "AcceptProposal";
      payload: CommandContext & {
        proposal_version: number;
        terms_hash: string;
      };
    }
  | {
      type: "DeclineHaggleSession";
      payload: CommandContext;
    };
