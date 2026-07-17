import { rm } from "node:fs/promises";
import { join } from "node:path";
import { tmpdir } from "node:os";

await rm(join(tmpdir(), "lets-haggle-demo-state"), {
  recursive: true,
  force: true,
});
