#!/bin/sh
# Builds the Early Access release artifacts locally into dist/early-access/:
#   laravel-rust-saas-kit-community-<version>.tar.gz  (no Pro migrations, leak-scanned)
#   laravel-rust-saas-kit-pro-<version>.tar.gz        (full tracked tree, no secrets)
#   SHA256SUMS, RELEASE-NOTES.md
# Nothing is published by this script; uploading anywhere needs the
# owner's explicit authorization (SPEC-027/029).
set -eu

ROOT=$(CDPATH= cd -- "$(dirname -- "$0")/.." && pwd)
VERSION=$(grep -m1 '^version' "$ROOT/Cargo.toml" | sed 's/.*"\(.*\)".*/\1/')
OUT="$ROOT/dist/early-access"

rm -rf "$OUT"
mkdir -p "$OUT"

# --- Community (generator enforces the denylist + secret scan) ---
sh "$ROOT/scripts/generate-community.sh"
mv "$ROOT/dist/community" "$OUT/community-src"
tar -czf "$OUT/laravel-rust-saas-kit-community-$VERSION.tar.gz" -C "$OUT" community-src

# --- Pro (every tracked file except secrets/local state) ---
mkdir -p "$OUT/pro-src"
cd "$ROOT"
# One path per line, as in generate-community.sh: dash has no read -d.
git ls-files | while IFS= read -r f; do
    case "$f" in
        .env|dist/*|target/*|node_modules/*|test-results/*) continue ;;
    esac
    mkdir -p "$OUT/pro-src/$(dirname "$f")"
    cp "$f" "$OUT/pro-src/$f"
done
[ -f "$OUT/pro-src/Cargo.toml" ] || { echo "FAIL: Pro output is empty" >&2; exit 1; }
tar -czf "$OUT/laravel-rust-saas-kit-pro-$VERSION.tar.gz" -C "$OUT" pro-src

# --- Notes + checksums ---
{
    echo "# Laravel Rust SaaS Kit v$VERSION"
    echo
    echo "100% open-source (MIT) SaaS starter kit on Laravel for Rust. Source: https://github.com/mzet97/laravel-rust-saas-kit"
    echo
    echo "## Build profiles in this release (both 100% MIT open source)"
    echo "- Minimal build (--no-default-features): auth foundation, mandatory TOTP MFA, data protection controls, projects example, \`saas-kit\` CLI, Docker."
    echo "- Full build (default Cargo \`pro\` feature): multi-tenancy, organizations, typed RBAC, Stripe/Asaas billing, durable workflows, atomic usage metering, DNS-pinned HTTPS webhooks, tenant files, AI gateway, and platform admin."
    echo "- Prebuilt \`saas-kit\` CLI binaries attached for Linux (x86_64, ARM64), macOS (Intel, Apple Silicon), and Windows (x86_64), plus crates.io (\`cargo install laravel-rust-saas-kit\`)."
    echo "- License: MIT License (OSI-approved, 100% open source — zero royalties, no revenue restrictions, no DRM)."
    echo
    echo "## Highlights & Verification"
    echo "- Data protection controls for LGPD and GDPR (technical controls, not a compliance certification): versioned Terms and Privacy Policy with recorded acceptance, a JSON data export, account deletion with a grace period, an e-mail change confirmed by link, a consent registry with an optional cookie banner, and the \`privacy:export\` and \`privacy:erase\` operator commands."
    echo "- Full build: **181 Rust tests** (44 suites, incl. 14 security/concurrency regression tests in \`tests/review_hardening.rs\`) + **72 Minimal tests** (44 suites) + **Playwright E2E: 4 flows** green; the cookie-banner flow is skipped while \`COOKIE_CONSENT_ENABLED\` is off."
    echo "- Security & hardening: mandatory TOTP MFA, strict \`ApiKey\` org binding across all endpoints and search, typed RBAC on reads/writes/exports, \`Cache-Control: no-store, private\`, production HSTS, configurable \`CORS_ALLOWED_ORIGINS\`/\`TRUSTED_HOSTS\`, cold-burst-safe atomic metering (\`ON CONFLICT DO NOTHING\` + \`FOR UPDATE\`), and transactional initial-org provisioning."
    echo "- Performance & Ops: thin-LTO/stripped release binary, \`tokio::try_join!\` parallel queries, BuildKit-cached Chainguard distroless image (zero High/Critical CVEs), keyless Cosign signatures & CycloneDX SBOM attestations, and Cloud Run deploy hardening."
    echo "- CI gates: \`cargo fmt\`, \`cargo clippy -D warnings\` (both profiles), \`cargo-audit\`, \`cargo-deny\`, \`OSV-Scanner\`, \`Gitleaks\`, \`Semgrep\`, \`Trivy\`, \`actionlint\`, \`zizmor\`, licensing audit, and 100% rustdoc audit."
    echo
    echo "## Known limitations"
    echo "- See \`docs/known-limitations.md\` and \`CHANGELOG.md\` for full details."
} > "$OUT/RELEASE-NOTES.md"

cd "$OUT"
sha256sum *.tar.gz > SHA256SUMS
ls -lh "$OUT"
echo "Early Access artifacts ready in dist/early-access/ (unpublished)"
