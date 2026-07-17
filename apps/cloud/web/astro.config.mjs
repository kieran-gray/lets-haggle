import { defineConfig } from "astro/config";
import { env } from "node:process";
import cloudflare from "@astrojs/cloudflare";
import clerk from "@clerk/astro";
import tailwindcss from "@tailwindcss/vite";

export default defineConfig({
  site: env.PUBLIC_URL,
  integrations: [clerk()],
  adapter: cloudflare({
    inspectorPort: false,
    persistState: env.CI ? false : true,
  }),
  output: "server",
  prefetch: {
    prefetchAll: true,
    defaultStrategy: "hover",
  },
  vite: {
    plugins: [tailwindcss()],
    esbuild: {
      jsx: "automatic",
      jsxImportSource: "react",
    },
  },
});
