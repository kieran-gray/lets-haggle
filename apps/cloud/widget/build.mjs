import { build } from "esbuild";
import { gzipSync } from "node:zlib";
import { readFileSync } from "node:fs";
import { rm, mkdir, copyFile, writeFile } from "node:fs/promises";
import { dirname, basename, join } from "node:path";
import { fileURLToPath } from "node:url";
import { createRequire } from "node:module";

const root = dirname(fileURLToPath(import.meta.url));
const dist = join(root, "dist");
const outdir = join(dist, "v1");

const require = createRequire(import.meta.url);
const FONT_SRC = join(
  dirname(require.resolve("@fontsource-variable/jetbrains-mono/package.json")),
  "files",
  "jetbrains-mono-latin-wght-normal.woff2",
);

const HEADERS = `/v1/embed.js
  Access-Control-Allow-Origin: *
  Cache-Control: public, max-age=600, must-revalidate

/v1/app-*.js
  Access-Control-Allow-Origin: *
  Cache-Control: public, max-age=31536000, immutable

/v1/fonts/*
  Access-Control-Allow-Origin: *
  Cache-Control: public, max-age=31536000, immutable
`;

await rm(dist, { recursive: true, force: true });

const common = {
  bundle: true,
  minify: true,
  sourcemap: false,
  target: ["es2020"],
  legalComments: "none",
  absWorkingDir: root,
  outdir,
};

const app = await build({
  ...common,
  entryPoints: { app: "src/app.ts" },
  format: "esm",
  entryNames: "[name]-[hash]",
  metafile: true,
});

const appOut = Object.keys(app.metafile.outputs).find((f) => f.endsWith(".js"));
const appFile = basename(appOut);

await build({
  ...common,
  entryPoints: { embed: "src/embed.ts" },
  format: "iife",
  entryNames: "[name]",
  define: { __LH_APP_FILE__: JSON.stringify(`./${appFile}`) },
});

await build({
  ...common,
  entryPoints: { resume: "src/resume.ts" },
  format: "esm",
  entryNames: "[name]",
});

await mkdir(join(outdir, "fonts"), { recursive: true });
await copyFile(FONT_SRC, join(outdir, "fonts", "jetbrains-mono.woff2"));
await writeFile(join(dist, "_headers"), HEADERS);

function report(file) {
  const buf = readFileSync(join(outdir, file));
  const gz = gzipSync(buf).length;
  const kb = (n) => `${(n / 1024).toFixed(2)}KB`;
  console.log(
    `  ${file.padEnd(28)} ${kb(buf.length).padStart(9)} raw  ${kb(gz).padStart(9)} gz`,
  );
}

console.log("built dist:");
report("embed.js");
report(appFile);
report("resume.js");
report("fonts/jetbrains-mono.woff2");
