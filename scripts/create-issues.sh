#!/usr/bin/env bash
# Creates one GitHub issue per "## " section of docs/wave-issues.md.
#
# Idempotent: labels are created or updated, and an issue whose exact title
# already exists (open or closed) is skipped. Run it from a clone with an
# authenticated `gh`:
#
#   bash scripts/create-issues.sh                 # current repository
#   bash scripts/create-issues.sh --repo owner/x  # another repository
#   bash scripts/create-issues.sh --dry-run       # print, create nothing
set -euo pipefail

cd "$(dirname "$0")/.."
file="docs/wave-issues.md"
repo=""
dry_run=false
while [ $# -gt 0 ]; do
  case "$1" in
    --repo) repo="$2"; shift 2 ;;
    --dry-run) dry_run=true; shift ;;
    *) echo "usage: $0 [--repo owner/name] [--dry-run]" >&2; exit 2 ;;
  esac
done

$dry_run || command -v gh >/dev/null || { echo "gh is required" >&2; exit 2; }
[ -f "$file" ] || { echo "$file not found" >&2; exit 2; }
repo_args=()
[ -n "$repo" ] && repo_args=(--repo "$repo")

label_color() {
  case "$1" in
    "Stellar Wave") echo "5319e7" ;;
    complexity:*) echo "fbca04" ;;
    type:*) echo "0e8a16" ;;
    *) echo "ededed" ;;
  esac
}

tmp="$(mktemp -d)"
trap 'rm -rf "$tmp"' EXIT

# Split the file: section N goes to $tmp/N.title, $tmp/N.labels, $tmp/N.body.
awk -v dir="$tmp" '
  /^## / { n++; sub(/^## /, ""); print > (dir "/" n ".title"); close(dir "/" n ".title"); next }
  n && /^Labels: / { sub(/^Labels: /, ""); print > (dir "/" n ".labels"); close(dir "/" n ".labels"); next }
  n { print >> (dir "/" n ".body") }
' "$file"

count=$(find "$tmp" -name '*.title' | wc -l)
[ "$count" -gt 0 ] || { echo "no issues found in $file" >&2; exit 2; }

existing="$tmp/existing"
if $dry_run; then
  : > "$existing"
else
  gh issue list "${repo_args[@]}" --state all --limit 1000 --json title --jq '.[].title' > "$existing"
fi

created=0
skipped=0
for i in $(seq 1 "$count"); do
  title="$(cat "$tmp/$i.title")"
  labels="$(cat "$tmp/$i.labels" 2>/dev/null || true)"
  if grep -qxF -- "$title" "$existing"; then
    echo "skip (exists): $title"
    skipped=$((skipped + 1))
    continue
  fi
  label_args=()
  IFS=',' read -ra parts <<< "$labels"
  for raw in "${parts[@]}"; do
    label="${raw#"${raw%%[! ]*}"}"; label="${label%"${label##*[! ]}"}"
    [ -n "$label" ] || continue
    label_args+=(--label "$label")
    if ! $dry_run; then
      gh label create "${repo_args[@]}" "$label" --color "$(label_color "$label")" --force >/dev/null
    fi
  done
  if $dry_run; then
    echo "would create: $title [${labels}]"
  else
    gh issue create "${repo_args[@]}" --title "$title" --body-file "$tmp/$i.body" "${label_args[@]}" >/dev/null
    echo "created: $title"
  fi
  created=$((created + 1))
done
echo "done: $created to create/created, $skipped skipped"
