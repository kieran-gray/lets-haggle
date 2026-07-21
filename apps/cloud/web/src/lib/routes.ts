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
  offerAccess: (id: string) => `/offers/${id}?stage=customer-access`,
  offerInstall: (id: string) => `/offers/${id}/install`,
  settings: "/settings",
  stripeSettings: "/settings/stripe",
} as const;

export const PRODUCT_SECTIONS = [
  routes.home,
  routes.haggles,
  routes.offers,
  routes.settings,
] as const;
