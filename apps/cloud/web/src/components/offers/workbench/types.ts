import type {
  OfferCatalogItemSnapshot,
  OfferConfiguration,
  OfferItemPolicy,
} from "@/lib/api";

export type ChangeConfiguration = (next: OfferConfiguration) => void;
export type UpdateItem = (
  index: number,
  patch: Partial<OfferCatalogItemSnapshot>,
) => void;
export type UpdatePolicy = (
  index: number,
  patch: Partial<OfferItemPolicy>,
) => void;
