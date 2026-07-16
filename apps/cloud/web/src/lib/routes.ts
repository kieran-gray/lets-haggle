export const routes = {
  home: "/",
  onboarding: "/onboarding",
  signIn: "/sign-in",
  signUp: "/sign-up",

  haggles: "/haggles",
  haggle: (id: string) => `/haggles/${id}`,
  offers: "/offers",
  newOffer: "/offers/new",
  offer: (id: string) => `/offers/${id}`,
} as const;

export const PRODUCT_SECTIONS = [routes.haggles, routes.offers] as const;
