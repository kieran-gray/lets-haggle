/*
 * This is the only file you need to edit.
 *
 * Prices are written in normal currency units, so 4800 means £4,800.
 * The prices shown here are presentation only. The active offer in Lets Haggle
 * remains authoritative for every negotiation and Checkout handoff.
 */
window.HAGGLE_PAGE_CONFIG = {
  page: {
    title: "Northline Studio · Launch site",
    description:
      "A focused launch site from an independent product studio, with a package you can shape to fit.",
  },

  merchant: {
    name: "Northline Studio",
    shortName: "NS",
    descriptor: "Independent product studio",
    location: "London · Working worldwide",
    availability: "Taking one August project",
    email: "hello@example.com",
  },

  offer: {
    reference: "Estimate 024",
    eyebrow: "A ten-day launch package",
    headline: "A sharp website, shaped to fit.",
    introduction:
      "I run a small independent studio, so the scope does not have to be rigid. If you need to trade time, features, or price, we can agree a version that works for both of us.",
    name: "Launch site",
    description:
      "Strategy, design, and a production-ready site for one focused launch.",
    currency: "GBP",
    locale: "en-GB",
    cadence: "One-off",

    /*
     * Add, remove, or reorder line items here. Set total to a number if your
     * listed package price differs from the sum of these items.
     */
    items: [
      {
        name: "Direction workshop",
        detail: "One focused session and an agreed page plan",
        amount: 800,
      },
      {
        name: "Visual system",
        detail: "Type, colour, components, and responsive layouts",
        amount: 1400,
      },
      {
        name: "Site build",
        detail: "Production build, CMS setup, and analytics",
        amount: 2100,
      },
      {
        name: "Launch support",
        detail: "QA, handover, and two weeks of fixes",
        amount: 500,
      },
    ],
    total: null,

    negotiable: ["Scope", "Timeline", "Payment schedule"],
    responseTime: "I usually reply within four hours.",
    fixedPriceLabel: "Book at the listed price",
    fixedPriceUrl:
      "mailto:hello@example.com?subject=Launch%20site%20at%20the%20listed%20price",
  },

  widget: {
    /*
     * Replace both values after deploying the Lets Haggle widget and creating
     * an active offer. Add this page's exact deployed origin to that offer.
     */
    endpoint: "https://YOUR-WIDGET.example.com",
    offerId: "YOUR_OFFER_ID",
    buttonLabel: "Haggle this package",
  },
};
