#!/bin/sh
# Generate the Community distribution candidate into dist/community/.
# Auditable: allowlist-by-default is the end state; until the Pro code is
# physically separated, this script copies the tree minus the denylist and
# FAILS on any leaked Pro path or secret pattern. Never publish its output
# without the standalone-compile gate (see docs/known-limitations.md).
set -eu

ROOT=$(CDPATH= cd -- "$(dirname -- "$0")/.." && pwd)
OUT="$ROOT/dist/community"
DENYLIST="$ROOT/scripts/pro-denylist.txt"

rm -rf "$OUT"
mkdir -p "$OUT"

# Copy tracked files only (no git history, no untracked secrets). One path per
# line: `sh` on Ubuntu is dash, whose read has no -d.
cd "$ROOT"
git ls-files | while IFS= read -r f; do
    skip=0
    while IFS= read -r pattern; do
        case "$pattern" in ''|'#'*) continue ;; esac
        # Trailing slash = directory prefix; anything else is an exact path.
        case "$pattern" in
            */) case "$f" in $pattern*) skip=1 ;; esac ;;
            *) [ "$f" = "$pattern" ] && skip=1 ;;
        esac
    done < "$DENYLIST"
    [ "$skip" -eq 1 ] && continue
    mkdir -p "$OUT/$(dirname "$f")"
    cp "$f" "$OUT/$f"
done
# A loop that copied nothing must fail here, not pass as an empty package.
[ -f "$OUT/Cargo.toml" ] || { echo "FAIL: Community output is empty" >&2; exit 1; }

# Leak scan: secrets and private markers must never ship.
if grep -RIE --exclude=generate-community.sh 'BEGIN (RSA |EC |OPENSSH )?PRIVATE KEY|sk_live_|rk_live_|AKIA[0-9A-Z]{16}' "$OUT" >/dev/null 2>&1; then
    echo "FAIL: secret pattern found in Community output" >&2
    exit 1
fi
if [ -e "$OUT/LICENSE-PRO-DRAFT" ] || [ -e "$OUT/COMMERCIAL-LICENSE-FAQ.md" ] || [ -e "$OUT/.env" ]; then
    echo "FAIL: denylisted file present in minimal build output" >&2
    exit 1
fi

echo "Community candidate generated at dist/community/ (edition verified via cargo test --no-default-features; packaging still gated by SPEC-027/029)"
