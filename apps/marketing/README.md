# Lets Haggle marketing site

The public Lets Haggle landing and About pages live in the `web/` npm workspace.

Run commands from `apps/marketing/web`, or use the root workspace commands:

- `npm run dev:marketing`
- `npm run build --workspace=@lets-haggle/marketing-web`
- `npm run typecheck --workspace=@lets-haggle/marketing-web`
- `npm run format:check --workspace=@lets-haggle/marketing-web`

The site is a static Astro build. It has no contact backend, subscriber store,
analytics client, or deployment configuration. The current calls to action use
email and LinkedIn links.
