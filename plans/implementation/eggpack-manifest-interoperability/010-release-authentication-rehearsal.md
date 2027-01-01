# Eggpack Manifest Interoperability Milestone 010 — Isolated release-authentication rehearsal

Status: active (hosted qualification pending)

Repository baseline: `6371a7131f0f5eb42b9d8a151d7872f5a33e7ee1`

Source roadmap:
- plans/subsystems/eggpack-manifest-interoperability-roadmap.md

Long-term requirements:
- plans/000-long-term-specification.md
- plans/001-terminology-and-domain-model.md

Applicable ADRs:
- plans/adrs/ADR-0003-verification-layers-and-transport-neutrality.md
- plans/adrs/ADR-0004-eggpack-producer-eggup-consumer-boundary.md

Primary class: infrastructure

## 1. Objective
Qualify one offline direct-artifact consumer preflight with actual domain-bound
ML-DSA and existing Eggup staged integrity, without implementing release policy.

## 2. Why this milestone is ready
The independent signature foundation exists as immutable EggServe source, not a
published dependency. A test-only sibling checkout is sufficient for qualification.

## 3. Current implementation evidence
Eggpack v1 validates bounded manifests and the Eggup adapter projects exact targets.
The core verifies staged SHA-256 integrity; that is not publisher authentication.

## 4. Invariants that must not regress
Existing manifests, root workspace dependencies/lock, core transaction semantics,
caller-selected destinations, and producer/consumer policy boundaries stay unchanged.

## 5. Scope
### In scope
Fixture-only raw-byte signature, exact external key/algorithm/identity policy, direct
projection, caller-selected destination and actual staged integrity witness.
### Explicitly out of scope
Producer envelope, real keys, rollback policy, live install, publication, archive/bundle
qualification, deployment, transport and production dependency integration.

## 6. Required production changes
None. Separate nonpublished workspace and dedicated CI lane.

## 7. Ordered work packages
Pin sibling upstream source and isolated lock; test actual ML-DSA signature before
schema parsing, identity and projection; test actual core staging and cleanup;
exercise negative cases; qualify native CI.

## 8. Failure, cancellation, restart, and contention semantics
No stage is reachable through a failed preflight. The existing core rejects
substituted staged bytes; all candidates are disposable and never committed.
This is not a crash or race qualification.

## 9. Compatibility and migration
Existing unsigned/legacy routes retain their accurate integrity-only semantics.
No fallback from strict fixture policy. Future production migration needs agreed
producer/consumer envelope/framing, version/algorithm and digest policy, independently
distributed trust roots and rotation/revocation/rollback state; no migration is activated.

## 10. Required tests
Positive 65/87, wrong key/domain/context/version, missing/tampered signature, valid lower
algorithm rejected under higher policy, raw manifest mutations, signed wrong identity,
invalid schema, unsupported bundle/archive, substituted artifact name/size/digest and
no live mutation.

## 11. Required verification commands
Pinned Rust 1.89 fixture fmt, Clippy and locked tests in
`.github/workflows/release-auth-rehearsal.yml` on Linux, macOS and Windows, plus unchanged
ordinary workspace CI. Local Mac pinned 1.89 fixture 5/5, Clippy/fmt and existing workspace
530 passed, zero failed, one intentional environment-dependent ignored.

## 12. Documentation updates
Fixture README and adapter/tooling architecture references describe only the
qualification and its limits; user-facing APIs are unchanged.

## 13. Acceptance criteria
Exact upstream source, isolated lock, five actual fixture tests and all existing
ordinary hosted gates. No product dependency or authority change.

## 14. Stop conditions
Missing/unavailable published provider is not worked around with a production Git pin.
Stop on any disagreement over framing, actual test evidence, or trust-policy semantics.

## 15. Closure evidence required
Record exact qualified commits and both hosted workflows before closure.

## 16. Handoff notes
After provider publication and reviewed Eggpack producer framing, evaluate an explicit
consumer-owned strict preflight; do not treat this synthetic witness as a release API
or qualification of a cryptographic module, signature deployment, or CNSA compliance.
