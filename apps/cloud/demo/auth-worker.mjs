const identities = {
  "demo-ready-token": {
    organisation_id: "org_demo_northline",
    organisation_name: "Northline Studio",
  },
  "demo-setup-token": {
    organisation_id: "org_demo_setup",
    organisation_name: "Northline Studio Setup",
  },
};

export default {
  async fetch(request) {
    const { token } = await request.json().catch(() => ({}));
    const identity = identities[token?.replace(/^Bearer\s+/i, "")];
    if (!identity) {
      return Response.json({ message: "Unauthorised" }, { status: 401 });
    }
    return Response.json({
      user: {
        user_id: "user_demo_owner",
        email: "owner@northline.demo",
        phone_number: null,
        first_name: "Northline",
        last_name: "Owner",
        name: "Northline Owner",
        organisation_id: identity.organisation_id,
        organisation_role: "org:admin",
      },
    });
  },
};
