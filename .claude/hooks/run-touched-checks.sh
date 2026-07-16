#!/usr/bin/env bash
# Stop hook: run each touched app/service's CI checks (format, lint, typecheck, tests).
#
# Mirrors the per-service jobs in .github/workflows/*. It looks at which files the
# working tree (plus any unpushed commits) has touched, maps each to the service that
# owns it, and runs that service's CI check commands. Silent when nothing relevant
# changed or everything passes; emits a decision:block with the failing output so the
# checks get fixed before the turn ends.
#
# Deliberately NOT run here (left to CI because they are heavy / need network):
#   - services/auth-service integration suite (worker-build + vitest-pool-workers)
#   - services/mail-service vitest (workers pool) and Playwright e2e
# Set SC_CHECKS_DRYRUN=1 to print the matched targets and the commands only.

set -uo pipefail

ROOT="${CLAUDE_PROJECT_DIR:-$(git rev-parse --show-toplevel 2>/dev/null)}"
[ -n "$ROOT" ] || exit 0
cd "$ROOT" 2>/dev/null || exit 0

input="$(cat 2>/dev/null || true)"
session_id="$(printf '%s' "$input" | jq -r '.session_id // "default"' 2>/dev/null || echo default)"

state_dir="${TMPDIR:-/tmp}/sc-touched-checks"
mkdir -p "$state_dir" 2>/dev/null || true
counter_file="$state_dir/${session_id}.count"
MAX_BLOCKS=5

# ---- touched files: working tree (tracked + untracked) + unpushed commits ----
changed="$(git status --porcelain --untracked-files=all 2>/dev/null | sed -e 's/^...//' -e 's/.* -> //')"
base="$(git rev-parse --abbrev-ref --symbolic-full-name '@{upstream}' 2>/dev/null || true)"
[ -n "$base" ] || base="$(git symbolic-ref -q --short refs/remotes/origin/HEAD 2>/dev/null || echo origin/main)"
committed="$(git diff --name-only "$base"...HEAD 2>/dev/null || true)"
files="$(printf '%s\n%s\n' "$changed" "$committed" | sed '/^$/d' | sort -u)"
[ -n "$files" ] || { rm -f "$counter_file"; exit 0; }

# ---- service ownership: dir prefix -> check kind (see run_target) ----
declare -A KIND=(
  [apps/cloud/web]=node_full
  [apps/cloud/mcp]=node_tc_test
  [apps/cloud/widget]=node_tc_test
  [apps/cloud/worker]=rust
  [apps/cloud/eval]=rust
  [apps/cloud/retrieval]=rust
  [apps/cloud/dispatcher]=rust
  [apps/cloud/workflows]=rust
  [apps/marketing/web]=node_marketing
  [apps/marketing/worker]=rust
  [packages/ask-stream]=node_tc_test
  [packages/chunking]=rust
  [packages/cloud-core]=rust
  [packages/event-sourcing-rs]=rust
  [packages/pipeline-spec]=rust
  [packages/workers-shared]=rust
  [services/auth-service]=rust
  [services/mail-service]=yarn_mail
)

declare -A HIT=()
while IFS= read -r f; do
  [ -n "$f" ] || continue
  for p in "${!KIND[@]}"; do
    if [ "$f" = "$p" ] || [ "${f#"$p"/}" != "$f" ]; then HIT[$p]=1; fi
  done
done <<< "$files"

if [ "${#HIT[@]}" -eq 0 ]; then rm -f "$counter_file"; exit 0; fi
targets=()
while IFS= read -r p; do [ -n "$p" ] && targets+=("$p"); done < <(printf '%s\n' "${!HIT[@]}" | sort)

fails=0
fail_report=""

run_step() { # label workdir cmd...
  local label="$1" wd="$2"; shift 2
  if [ -n "${SC_CHECKS_DRYRUN:-}" ]; then
    printf '  %-32s %s\n' "$label" "$*"
    return 0
  fi
  local out rc
  out="$(cd "$ROOT/$wd" 2>/dev/null && "$@" 2>&1)"; rc=$?
  if [ "$rc" -ne 0 ]; then
    fails=$((fails + 1))
    fail_report+=$'\n'"### ${label} failed (exit ${rc}): $*"$'\n'
    fail_report+="$(printf '%s\n' "$out" | tail -n 40)"$'\n'
  fi
}

run_target() { # dir kind
  local dir="$1" kind="$2"
  [ -n "${SC_CHECKS_DRYRUN:-}" ] && echo "$dir ($kind):"
  case "$kind" in
    rust)
      run_step "$dir fmt" "$dir" cargo fmt --check
      run_step "$dir clippy" "$dir" cargo clippy --target wasm32-unknown-unknown -- -D warnings
      run_step "$dir test" "$dir" cargo test
      ;;
    node_full)
      run_step "$dir format:check" "$dir" npm run format:check
      run_step "$dir lint:check" "$dir" npm run lint:check
      run_step "$dir typecheck" "$dir" npm run typecheck
      run_step "$dir test" "$dir" npm test
      ;;
    node_tc_test)
      run_step "$dir typecheck" "$dir" npm run typecheck
      run_step "$dir test" "$dir" npm test
      ;;
    node_marketing)
      run_step "$dir format:check" "$dir" npm run format:check
      run_step "$dir typecheck" "$dir" npm run typecheck
      ;;
    yarn_mail)
      run_step "$dir format:check" "$dir" yarn format:check
      run_step "$dir tsc" "$dir" yarn tsc --noEmit
      ;;
  esac
}

for p in "${targets[@]}"; do run_target "$p" "${KIND[$p]}"; done

[ -n "${SC_CHECKS_DRYRUN:-}" ] && exit 0

if [ "$fails" -eq 0 ]; then
  rm -f "$counter_file"
  exit 0
fi

count=$(( $(cat "$counter_file" 2>/dev/null || echo 0) + 1 ))
echo "$count" > "$counter_file"
if [ "$count" -gt "$MAX_BLOCKS" ]; then
  rm -f "$counter_file"
  jq -n --arg m "Touched-app checks still failing after ${MAX_BLOCKS} attempts; leaving them for you to resolve." '{systemMessage: $m}'
  exit 0
fi

reason="Touched-app CI checks failed (${fails}). Fix these before finishing (for format failures run the formatter, e.g. \`npm run format\` / \`cargo fmt\`):${fail_report}"
jq -n --arg r "$reason" '{decision: "block", reason: $r}'
exit 0
