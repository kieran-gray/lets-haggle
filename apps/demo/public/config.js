const letsHaggleOfferIds = {
  "Annual creative partnership": "ofr_live.b3JnXzNHcEhQVThoWFU1VkY1d1BDNFlxcHdDUWJlWg.ZZvfL7mNESVul-nK-HNASQ",
  "Focused project sprint": "ofr_live.b3JnXzNHcEhQVThoWFU1VkY1d1BDNFlxcHdDUWJlWg.KDH4a2wOfGtx3y8QOzFubQ",
  "Campaign launch system": "ofr_live.b3JnXzNHcEhQVThoWFU1VkY1d1BDNFlxcHdDUWJlWg.iXfPBK3ghhiFwzLQOiR-KA"
};

window.NORTHLINE_DEMO = {
  endpoint: "https://haggle.lets-haggle.com",
  offers: [
    {
      offerId: letsHaggleOfferIds["Focused project sprint"],
      name: "Focused project sprint",
      description:
        "A senior team for two focused weeks, with optional workshop and testing support when the brief needs it.",
      shortDescription: "Two weeks · workshop and testing add-ons",
      cadence: "One time",
      items: [
        {
          name: "Project sprint",
          description: "A focused two-week design and delivery engagement.",
          unitAmount: 480000,
          required: true,
        },
        {
          name: "Stakeholder workshop",
          description:
            "A facilitated half-day to align the brief and decision makers.",
          unitAmount: 120000,
          required: false,
        },
        {
          name: "Prototype testing",
          description:
            "One moderated testing round with a concise findings report.",
          unitAmount: 160000,
          required: false,
        },
      ],
    },
    {
      offerId: letsHaggleOfferIds["Campaign launch system"],
      name: "Campaign launch system",
      description:
        "A launch idea, visual language, and channel-ready toolkit, with optional film and social rollout support.",
      shortDescription: "Campaign idea · film and social add-ons",
      cadence: "One time",
      items: [
        {
          name: "Campaign system",
          description: "One launch campaign with a reusable visual system.",
          unitAmount: 840000,
          required: true,
        },
        {
          name: "Launch film",
          description:
            "A short launch film with edit, sound, and delivery masters.",
          unitAmount: 280000,
          required: false,
        },
        {
          name: "Social rollout kit",
          description:
            "Channel-ready launch assets for the first social rollout.",
          unitAmount: 180000,
          required: false,
        },
      ],
    },
    {
      offerId: letsHaggleOfferIds["Annual creative partnership"],
      name: "Annual creative partnership",
      description:
        "A reserved creative team with production support and optional priority access for the work that shapes your year.",
      shortDescription: "Reserved team · production support",
      cadence: "Annual programme",
      items: [
        {
          name: "Creative studio retainer",
          description: "A reserved senior creative team across the year.",
          unitAmount: 650000,
          required: true,
        },
        {
          name: "Post-production allowance",
          description: "Editing, motion, sound, and delivery support.",
          unitAmount: 350000,
          required: true,
        },
        {
          name: "Priority turnaround",
          description: "A four-hour response window for urgent work.",
          unitAmount: 200000,
          required: false,
        },
      ],
    },
  ],
};
