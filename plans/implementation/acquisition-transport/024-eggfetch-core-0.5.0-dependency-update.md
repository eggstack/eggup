# Acquisition Transport Milestone 024 — eggfetch-core 0.5.0 dependency update

Status: candidate; exact hosted qualification pending

Repository baseline: `1354f060f6f8e366872bbc5f6514a5a725df0b83` (m022-workspace-0.2.2-release-readiness). This branch retains the published 0.2.2 source ancestry and release closure. Default main is behind this release branch; owner reconciliation remains separate.

Source roadmap: plans/subsystems/acquisition-transport-roadmap.md
Applicable ADRs: ADR-0001, ADR-0003, ADR-0004 (classification only).
Primary class: infrastructure.

## 1. Objective

Update only the native Eggfetch adapter implementation dependency to published Eggfetch 0.5.0.

## 2. Why this milestone is ready

M023 published Eggup acquisition then Eggfetch 0.2.2. The actual registry archives for Eggfetch core and HTTP CONNECT 0.5.0 are non-yanked, share Cargo VCS `0dcb024ff59f9c36f4ce83cf3c0cd697b4fb530c`, and match official SHA-256 values:

- core: `9b7cbb546e1b770b76e5ee35f84ae502596741d018fecc4cd85efa4a6f5bfe00`
- HTTP CONNECT: `f5cdde2a3a9eeb0a785e82e56a32d35cf02815b8418914601f4a0579804a3e19`

## 3. Current implementation evidence

The 0.2.2 source retains `eggfetch-core ^0.4.0`, default features disabled, four explicit features, and a version diagnostic plus test. Actual published adapter 0.2.2 uses the same requirement and feature policy. Upstream 0.5.0 preserves those feature names, but its own default enables AWS-LC/PQC; this adapter intentionally does not select that default. API compatibility must be demonstrated by actual compilation and tests.

## 4. Invariants that must not regress

HTTP/1 only; full hostname/certificate validation and existing roots; strict redirect/downgrade rules; explicit proxy decision; bounded time/bytes; hard failures terminal, never silent direct fallback; no configured logical retry policy; existing streaming/no-clobber and diagnostic redaction. The zero-dependency acquisition seam and Curl-only graph remain isolated.

## 5. Scope

Registry dependency and generated lock, version diagnostic/test, corresponding documentation. No additional features, protocol, provider, trust, routing, package version or policy change.

## 6. Required production changes

Use the existing caret syntax for 0.5.0, update the lock with Cargo 1.89 and diagnostic/test. Keep all Eggup package versions and Eggpack exact pins at the 0.2.2 source baseline. No separate version bump until authorized publication preparation.

## 7. Ordered work packages

Verify release archives; resolve and inspect the exact lock; compile and test adapter call sites; review active graph, docs truth, and fresh exact native qualification.

## 8. Failure, cancellation, restart, and contention semantics

No live runtime state mutation. Resolver or test failure blocks qualification. Preserve current request deadlines and cancellation, fail-closed proxy and existing typed failure classification.

## 9. Compatibility and migration

0.4 to 0.5 is a pre-1.0 minor boundary; require actual compile/runtime evidence. No public adapter API change intended. Published 0.2.2 remains immutable and receives no changes absent separate authorized release.

## 10. Required tests

Existing adapter tests and example, fallback and footprint boundaries, strict redirect/proxy and typed errors, metadata and artifact streaming/deadlines, workspace all-feature tests.

## 11. Required verification commands

```sh
cargo +1.89 update -p eggfetch-core --precise 0.5.0
cargo +1.89 check --workspace --all-targets --locked
cargo test -p eggup-eggfetch --all-targets --locked
cargo clippy -p eggup-eggfetch --all-targets --locked -- -D warnings
cargo tree -p eggup-eggfetch --locked -e normal,build
cargo tree -p eggup-transport-footprint --no-default-features --features curl --locked -e normal,build
./scripts/check-local.sh
```

Record actual hosted Stable, MSRV, Linux systemd, macOS, and Windows lanes on the candidate. Do not describe unavailable local checks as passed.

## 12. Documentation updates

Update both changelogs, current source architecture summary/deep dive, release status and roadmap/registry. Historical publication records remain unchanged.

## 13. Acceptance criteria

Generated exact 0.5.0 core and CONNECT lock checksums; no Git dependencies or feature broadening; exact adapter and workspace tests pass including native footprint boundaries; candidate status distinct from release.

## 14. Stop conditions

No weakening trust, privacy, fallback, protocol policy, or dependency boundaries. No merge, publication, tag, release, or base branch modification under this milestone.

## 15. Closure evidence required

Exact candidate commit, reviewed registry archives and actual generated lock hash, runtime test logs by platform and dependency graph review. The pinned Rust 1.89 Linux resolver rehearsal at `9a04da63ddce1376666af96737b1495a08b7fb11`, [run 53036487015](https://github.com/eggstack/eggup/actions/runs/53036487015), passed exact lock generation, SHA verification, workspace all-target check, format, adapter Clippy and 30 applicable adapter tests (25 + 3 + 2, zero ignored). Generated lock SHA-256 `8bf7ddf8df5e950cd4cb010775127337cba6f49abebf09982b8da26e866c6fbb` (39,391 bytes) has the same 169 package identities except the two Eggfetch version/checksum replacements; no other package stanza changed. The active adapter graph has no h3, Quinn, AWS-LC, or eggnet-tls, and the Curl-only graph has only the footprint fixture, seam, and Curl adapter. This independent rehearsal is not the final draft CI. Full native gates pending; closure is not yet claimed.

## 16. Handoff notes

After qualification, owner reviews this scoped PR against the released-source branch, then decides how to reconcile the older default branch and prepare a new publishable version. No registry or branch merge is performed here.
