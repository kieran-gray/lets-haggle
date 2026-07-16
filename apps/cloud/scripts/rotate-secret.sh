#!/usr/bin/env bash
# Rotates a shared secret across every cloud Worker that declares it.
#
# Why this exists: each Worker keeps its own encrypted copy of a secret
# (`wrangler secret put` writes one value per script). Several secrets are
# shared across Workers — R2_S3_ACCESS_KEY_ID, R2_S3_SECRET_ACCESS_KEY,
# CLOUDFLARE_API_TOKEN, NANGO_SECRET_KEY, NANGO_WEBHOOK_SECRET and
# LLAMAPARSE_WEBHOOK_SECRET — so rolling one upstream meant manually
# re-pushing the new value to every Worker and easily missing one. This reads
# each Worker's wrangler.jsonc `secrets.required`, builds the secret -> Workers
# map, and pushes a single new value to all of them at once.
#
# The new value is read once from a hidden prompt (or piped on stdin) and
# handed to wrangler over stdin, so it never lands in argv, the process list,
# or shell history.
#
# Usage:
#   ./scripts/rotate-secret.sh list                  # show the secret -> workers map
#   ./scripts/rotate-secret.sh rotate <SECRET>       # roll the prod value on every worker
#   ./scripts/rotate-secret.sh rotate <SECRET> --dev # update local .dev.vars instead of prod
#   ./scripts/rotate-secret.sh setup                 # walk through every prod secret
#
# Pipe a value (CI):   echo -n "$NEW" | ./scripts/rotate-secret.sh rotate <SECRET> --stdin
#
# Env:
#   CLOUDFLARE_API_TOKEN   auth for `wrangler secret put` (or run `wrangler login` first)
#   DRY_RUN=1              print the targets and exit without pushing
set -euo pipefail

SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
CLOUD_DIR="$(cd "$SCRIPT_DIR/.." && pwd)"
ROOT_DIR="$(cd "$CLOUD_DIR/../.." && pwd)"

usage() {
  sed -n '2,30p' "$0" | sed 's/^# \{0,1\}//'
  exit "${1:-0}"
}

wrangler_cmd() {
  if [[ -x "$ROOT_DIR/node_modules/.bin/wrangler" ]]; then
    "$ROOT_DIR/node_modules/.bin/wrangler" "$@"
  else
    npx --yes wrangler "$@"
  fi
}

put_secret() {
  local secret="$1" config="$2" value="$3"
  printf '%s' "$value" | CI=1 wrangler_cmd secret put "$secret" --config "$config"
}

worker_name() {
  local p="${1#*apps/cloud/}"
  echo "${p%/wrangler.jsonc}"
}

# Emits "SECRET<TAB>/abs/path/wrangler.jsonc" for every required secret in
# every Worker config. Parses jsonc (comments + trailing commas) string-aware
# so URLs containing // are never mistaken for comments.
mapping() {
  local prog
  read -r -d '' prog <<'NODE' || true
const fs = require('fs');
function strip(s) {
  let out = '', i = 0, inStr = false, esc = false;
  while (i < s.length) {
    const c = s[i];
    if (inStr) {
      out += c;
      if (esc) esc = false;
      else if (c === '\\') esc = true;
      else if (c === '"') inStr = false;
      i++; continue;
    }
    if (c === '"') { inStr = true; out += c; i++; continue; }
    if (c === '/' && s[i + 1] === '/') { while (i < s.length && s[i] !== '\n') i++; continue; }
    if (c === '/' && s[i + 1] === '*') { i += 2; while (i < s.length && !(s[i] === '*' && s[i + 1] === '/')) i++; i += 2; continue; }
    out += c; i++;
  }
  return out;
}
for (const p of process.argv.slice(1)) {
  let raw;
  try { raw = fs.readFileSync(p, 'utf8'); } catch { continue; }
  let cfg;
  try { cfg = JSON.parse(strip(raw).replace(/,(\s*[}\]])/g, '$1')); }
  catch (e) { process.stderr.write(`skip ${p}: ${e.message}\n`); continue; }
  const req = (cfg.secrets && cfg.secrets.required) || [];
  for (const s of req) process.stdout.write(`${s}\t${p}\n`);
}
NODE
  node -e "$prog" "$CLOUD_DIR"/*/wrangler.jsonc
}

list() {
  mapping | sort | awk -F'\t' '
    {
      name = $2; sub(/.*apps\/cloud\//, "", name); sub(/\/wrangler.jsonc/, "", name)
      workers[$1] = workers[$1] " " name; count[$1]++
    }
    END {
      for (s in workers) printf "%-26s %d%s %s\n", s, count[s], (count[s] > 1 ? "  [shared]" : ""), workers[s]
    }' | sort
}

targets_for() {
  mapping | awk -F'\t' -v s="$1" '$1 == s { print $2 }'
}

secret_names() {
  mapping | cut -f1 | sort -u
}

update_dev_var() {
  local file="$1" key="$2" value="$3" tmp
  tmp="$(mktemp)"
  if [[ -f "$file" ]] && grep -q "^${key}=" "$file"; then
    KEY="$key" VAL="$value" awk '
      BEGIN { k = ENVIRON["KEY"]; v = ENVIRON["VAL"] }
      $0 ~ "^" k "=" { print k "=" v; next }
      { print }' "$file" >"$tmp"
  else
    [[ -f "$file" ]] && cat "$file" >"$tmp"
    [[ -s "$tmp" && -n "$(tail -c1 "$tmp")" ]] && echo >>"$tmp"
    KEY="$key" VAL="$value" awk 'BEGIN { print ENVIRON["KEY"] "=" ENVIRON["VAL"] }' >>"$tmp"
  fi
  mv "$tmp" "$file"
}

rotate() {
  local secret="" dev=0 from_stdin=0 arg
  for arg in "$@"; do
    case "$arg" in
      --dev) dev=1 ;;
      --stdin) from_stdin=1 ;;
      -*) echo "unknown flag: $arg" >&2; exit 1 ;;
      *) secret="$arg" ;;
    esac
  done
  [[ -n "$secret" ]] || usage 1

  local -a cfgs=()
  while IFS= read -r line; do cfgs+=("$line"); done < <(targets_for "$secret")
  [[ ${#cfgs[@]} -gt 0 ]] || {
    echo "no worker declares '$secret' in its wrangler.jsonc secrets.required" >&2
    echo "run '$0 list' to see known secrets" >&2
    exit 1
  }

  echo "secret  $secret"
  echo "targets (${#cfgs[@]}):"
  local c
  for c in "${cfgs[@]}"; do echo "  - $(worker_name "$c")"; done

  if [[ "${DRY_RUN:-}" == "1" ]]; then
    echo "DRY_RUN — not pushing"
    return
  fi

  local value
  if [[ $from_stdin -eq 1 ]]; then
    IFS= read -r value
  else
    read -rs -p "new value for $secret: " value; echo
  fi
  [[ -n "$value" ]] || { echo "empty value, aborting" >&2; exit 1; }

  if [[ $dev -eq 1 ]]; then
    for c in "${cfgs[@]}"; do
      update_dev_var "$(dirname "$c")/.dev.vars" "$secret" "$value"
      echo "updated $(worker_name "$c")/.dev.vars"
    done
    echo "done — restart 'wrangler dev' to pick up the new value"
    return
  fi

  local ok
  read -r -p "push to ${#cfgs[@]} worker(s) in Cloudflare? [y/N] " ok
  [[ "$ok" == "y" || "$ok" == "Y" ]] || { echo "aborted"; exit 1; }

  for c in "${cfgs[@]}"; do
    echo "-> $(worker_name "$c")"
    put_secret "$secret" "$c" "$value"
  done
  echo "rotated $secret across ${#cfgs[@]} worker(s)"
}

setup() {
  local -a secrets=()
  while IFS= read -r line; do secrets+=("$line"); done < <(secret_names)
  [[ ${#secrets[@]} -gt 0 ]] || {
    echo "no required secrets found in cloud Worker configs" >&2
    exit 1
  }

  echo "The following production secrets will be configured:"
  echo
  list
  echo

  if [[ "${DRY_RUN:-}" == "1" ]]; then
    echo "DRY_RUN - not prompting or pushing"
    return
  fi

  local ok
  read -r -p "continue and push secrets to Cloudflare? [y/N] " ok
  [[ "$ok" == "y" || "$ok" == "Y" ]] || { echo "aborted"; exit 1; }

  local secret value c
  local configured=0 skipped=0
  for secret in "${secrets[@]}"; do
    local -a cfgs=()
    while IFS= read -r line; do cfgs+=("$line"); done < <(targets_for "$secret")

    echo
    echo "$secret -> ${#cfgs[@]} worker(s)"
    for c in "${cfgs[@]}"; do echo "  - $(worker_name "$c")"; done
    read -rs -p "value (Enter to skip): " value
    echo

    if [[ -z "$value" ]]; then
      echo "skipped $secret"
      skipped=$((skipped + 1))
      continue
    fi

    for c in "${cfgs[@]}"; do
      echo "-> $(worker_name "$c")"
      put_secret "$secret" "$c" "$value"
    done
    value=""
    configured=$((configured + 1))
    echo "configured $secret"
  done

  unset value
  echo
  echo "done: $configured configured, $skipped skipped"
}

main() {
  command -v node >/dev/null || { echo "node is required" >&2; exit 1; }
  local cmd="${1:-}"
  case "$cmd" in
    list) list ;;
    rotate) shift; rotate "$@" ;;
    setup) setup ;;
    -h | --help | "") usage 0 ;;
    *) echo "unknown command: $cmd" >&2; usage 1 ;;
  esac
}

main "$@"
