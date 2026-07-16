export interface AuthLike {
  userId?: string | null;
  orgId?: string | null;
  orgName?: string | null;
  orgSlug?: string | null;
  orgRole?: string | null;
}

export interface ActiveOrg {
  id: string;
  name: string;
  slug: string;
  role: string | null;
  capabilities: string[];
}

export type OfferLifecycle = "draft" | "active" | "paused";
export type OfferBillingMode = "one_time" | "subscription";
export type OfferBillingInterval = "month" | "year";
export type OfferCheckoutMode = "stripe_hosted" | "merchant_managed";

export interface OfferCatalogItemSnapshot {
  item_id: string;
  stripe_product_id: string | null;
  stripe_price_id: string | null;
  name: string;
  description: string | null;
  unit_amount: number;
  quantity: number;
  required: boolean;
}

export interface OfferItemPolicy {
  item_id: string;
  customer_can_remove: boolean;
  minimum_quantity: number;
  maximum_quantity: number;
  customer_can_suggest_unit_amount: boolean;
  minimum_unit_amount: number;
  maximum_unit_amount: number;
  unit_amount_increment: number;
  depends_on: string[];
}

export interface OfferTheme {
  primary: string;
  surface: string;
  text: string;
  muted: string;
  border: string;
}

export interface OfferConfiguration {
  name: string;
  merchant_display_name: string;
  currency: string;
  billing_mode: OfferBillingMode;
  billing_interval: OfferBillingInterval | null;
  checkout: {
    mode: OfferCheckoutMode;
    stripe_connected_account_id: string | null;
    success_url: string | null;
    cancel_url: string | null;
  };
  catalog_snapshot: OfferCatalogItemSnapshot[];
  policy: OfferItemPolicy[];
  allowed_origins: string[];
  terms_version: string;
  terms_url: string;
  response_expectation_hours: number;
  theme: OfferTheme;
}

export interface Offer {
  offer_aggregate_id: string;
  offer_id: string;
  organisation_id: string;
  lifecycle: OfferLifecycle;
  config_version: number;
  configuration: OfferConfiguration;
  baseline_total: number;
  created_at: string;
  updated_at: string;
}

export type HaggleLifecycle = "active" | "agreed" | "declined" | "expired";
export type HaggleParticipantRole = "customer" | "owner";
export type HaggleCheckoutStatus = "preparing" | "ready" | "attention";

export interface HaggleCheckout {
  mode: OfferCheckoutMode;
  status: HaggleCheckoutStatus;
  checkout_url?: string | null;
  reason_code?: string | null;
}

export interface HaggleProposalItem {
  item_id: string;
  name: string;
  description?: string | null;
  quantity: number;
  unit_amount: number;
  required: boolean;
}

export interface HaggleProposal {
  proposal_version: number;
  based_on_version?: number | null;
  proposer: HaggleParticipantRole;
  currency: string;
  billing_mode: OfferBillingMode;
  billing_interval?: OfferBillingInterval | null;
  items: HaggleProposalItem[];
  total: number;
  note?: string | null;
  terms_version: string;
  terms_hash: string;
  created_at: string;
}

export interface OwnerHaggleInboxRow {
  session_id: string;
  offer_id: string;
  offer_name: string;
  customer_contact_display: string;
  contact_address_status: "unverified";
  lifecycle: HaggleLifecycle;
  turn?: HaggleParticipantRole | null;
  proposal_version: number;
  total: number;
  currency: string;
  session_version: number;
  initialized: boolean;
  last_activity_at: string;
}

export interface OwnerHaggleInbox {
  rows: OwnerHaggleInboxRow[];
}

export interface OwnerHaggle {
  session_id: string;
  session_version: number;
  organisation_id: string;
  offer_id: string;
  offer_name: string;
  customer_contact_display: string;
  contact_address_status: "unverified";
  lifecycle: HaggleLifecycle;
  turn?: HaggleParticipantRole | null;
  current_proposal: HaggleProposal;
  offer_items: Array<{
    item_id: string;
    name: string;
    description?: string | null;
    unit_amount: number;
    quantity: number;
    required: boolean;
    customer_can_remove: boolean;
    customer_can_change_quantity: boolean;
    customer_can_suggest_unit_amount: boolean;
  }>;
  proposal_ledger: HaggleProposal[];
  allowed_actions: {
    make_counterproposal: boolean;
    accept_proposal: boolean;
    decline: boolean;
    close: boolean;
  };
  agreement?: {
    agreement_id: string;
    agreement_version: number;
    proposal: HaggleProposal;
    accepted_by: HaggleParticipantRole;
    accepted_at: string;
    terms_hash: string;
  } | null;
  checkout?: HaggleCheckout | null;
  owner_notification_status: "pending" | "accepted" | "attention";
  session_deadline: string;
  response_expectation_hours: number;
}
