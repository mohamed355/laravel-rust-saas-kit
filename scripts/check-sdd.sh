#!/bin/sh
# Structural SDD audit: fails (exit 1) listing every gap when the spec
# tree drifts from the constitution structure. Run before releases.
set -u

FAIL=0
err() { echo "GAP: $1"; FAIL=1; }

for t in spec-template plan-template tasks-template checklist-template; do
    [ -f ".specify/templates/$t.md" ] || err "missing template $t"
done
[ -f ".specify/memory/constitution.md" ] || err "missing constitution"

SPECS="000-product-vision 001-project-foundation 002-design-system 003-identity 004-multi-tenancy 005-authorization 006-organizations 007-billing 008-subscriptions 009-entitlements 010-feature-flags 011-notifications 012-queues 013-durable-workflows 014-storage 015-audit 016-admin-console 017-public-api 018-webhooks 019-search 020-realtime 021-observability 022-analytics 023-ai 024-internationalization 025-security 026-deployment 027-commercial-distribution 028-developer-experience 029-release-readiness 031-data-protection"
for s in $SPECS; do
    [ -f "specs/$s/spec.md" ] || err "missing specs/$s/spec.md"
done

IMPLEMENTED="001-project-foundation 002-design-system 003-identity 004-multi-tenancy 005-authorization 006-organizations 007-billing 008-subscriptions 009-entitlements 010-feature-flags 012-queues 013-durable-workflows 015-audit 016-admin-console 017-public-api 028-developer-experience 031-data-protection"
for s in $IMPLEMENTED; do
    for f in plan.md tasks.md acceptance.md verification.md; do
        [ -f "specs/$s/$f" ] || err "missing specs/$s/$f"
    done
done

for n in 001 002 003 004 005 006 007 008 009 010 011 012 013 014 015 016; do
    ls docs/decisions/adr-$n-*.md >/dev/null 2>&1 || err "missing ADR-$n record"
done

[ -f "specs/017-public-api/contracts/openapi.yaml" ] || err "missing API contract"
[ -f "docs/architecture/data-model.md" ] || err "missing data model"
[ -f "docs/architecture/privacy-data-map.md" ] || err "missing privacy data map"
[ -f "docs/requirements-traceability.md" ] || err "missing traceability"

if [ "$FAIL" -eq 0 ]; then
    echo "SDD structure audit: OK (31 specs, 4 templates, 16 ADRs, contracts, data model, privacy data map, traceability)"
fi
exit $FAIL
