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

export type StripeEnvironment = "sandbox" | "live";
export type StripeConnectionState =
  "pending" | "active" | "auth_error" | "disconnected";
export type StripeCatalogState = "syncing" | "ready" | "attention";

export interface StripeCatalogSummary {
  state: StripeCatalogState;
  product_count: number;
  price_count: number;
  eligible_price_count: number;
  last_synced_at: string | null;
  last_error_code: string | null;
}

export interface StripeConnection {
  stripe_connection_id: string;
  organisation_id: string;
  environment: StripeEnvironment;
  state: StripeConnectionState;
  stripe_account_id: string | null;
  display_name: string | null;
  last_error_code: string | null;
  created_at: string;
  updated_at: string;
  catalog: StripeCatalogSummary | null;
}

export interface StripeCatalogProduct {
  catalog_product_id: string;
  name: string;
  description: string | null;
  active: boolean;
}

export interface StripeCatalogPrice {
  catalog_price_id: string;
  catalog_product_id: string;
  active: boolean;
  currency: string;
  unit_amount: number | null;
  price_type: "one_time" | "recurring";
  recurring_interval: string | null;
  recurring_interval_count: number | null;
}

export interface StripeCatalog {
  stripe_catalog_id: string;
  stripe_connection_id: string;
  state: StripeCatalogState;
  products: StripeCatalogProduct[];
  prices: StripeCatalogPrice[];
  last_synced_at: string | null;
  last_error_code: string | null;
}

export type OfferLifecycle = "draft" | "active" | "paused";
export type OfferBillingMode = "one_time" | "subscription";
export type OfferBillingInterval = "month" | "year";
export type OfferCheckoutMode = "stripe_hosted" | "merchant_managed";

export interface OfferCatalogItemSnapshot {
  item_id: string;
  stripe_catalog_price_id: string | null;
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

export interface OfferConfiguration {
  name: string;
  merchant_display_name: string;
  currency: string;
  billing_mode: OfferBillingMode;
  billing_interval: OfferBillingInterval | null;
  checkout: {
    mode: OfferCheckoutMode;
    stripe_connection_id: string | null;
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

export interface OfferWorkbenchReadModel {
  offer: Offer | null;
  stripe_connections: StripeConnection[];
  stripe_catalogs: StripeCatalog[];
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

export interface OwnerEditableItemConstraint {
  item_id: string;
  minimum_quantity: number;
  maximum_quantity: number;
  minimum_unit_amount: number;
  maximum_unit_amount: number;
  unit_amount_increment: number;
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
  editable_constraints: OwnerEditableItemConstraint[];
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
