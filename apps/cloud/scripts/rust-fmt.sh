#!/usr/bin/env bash
set -euo pipefail

repo_root="$(cd "$(dirname "${BASH_SOURCE[0]}")/../../.." && pwd)"
cd "$repo_root"

mapfile -t pkgs < <(
  cargo metadata --no-deps --format-version 1 \
    | node -e 'const m=JSON.parse(require("fs").readFileSync(0,"utf8"));for(const p of m.packages)console.log(p.name);'
)

args=()
for p in "${pkgs[@]}"; do
  args+=(-p "$p")
done

exec cargo fmt "${args[@]}" "$@"
