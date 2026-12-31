# Eggup architecture overview

Bird's-eye view of the workspace: what each module owns, which invariants are
cross-cutting, and where to read deeper. Every crate in the workspace appears
exactly once in the [module map](#module-map) and links to its own deep dive.

This document is an **index and orientation layer**, not a contract. Authoritative
contracts are the `plans/` documents and the per-crate contract docs under
`crates/eggup-core/docs/`. Where this file and a contract disagree, the contract
wins.

## How to use this document

| If you want to… | Read |
|---|---|
| Orient in under five minutes | [The one-paragraph model](#the-one-paragraph-model) + [module map](#module-map) |
| Review a change's blast radius | [Dependency graph](#dependency-graph) + [boundary rules](#boundary-rules-what-must-not-cross) |
| Check whether a claim is actually implemented | [Cross-cutting invariants](#cross-cutting-invariants) → deep dive |
| Do a real review of one component | The linked deep dive under [deep-dive index](#deep-dive-index-review-entry-points) |
| Understand the data flow end to end | [Composition paths](#composition-paths) |
| Understand why the design is shaped this way | [`plans/000`–`003`](../plans/000-long-term-specification.md) + [`plans/adrs/`](../plans/adrs/README.md) |
| Know what an agent must do before landing a change | [AGENTS.md](../AGENTS.md) — a thin index; the rules themselves live in [tooling-governance.md](tooling-governance.md) |

## The one-paragraph model

Eggup separates **policy from local update mechanism**. A consumer resolves a
release and acquires local inputs; `eggup-core` validates, stages, and commits an
explicitly described artifact set. Network transport, authenticity trust choices,
release ordering, service lifecycle, and producer-side bootstrap installers are
separate layers. Eggpack owns release contracts, packaging, and bootstrap
generation; Eggup stays usable with non-Eggpack releases. Integrity is SHA-256
checksum evidence only — the workspace makes **no authenticity or signature claim
anywhere**, by design ([ADR-0003](../plans/adrs/ADR-0003-verification-layers-and-transport-neutrality.md)).

The workspace is deliberately **dependency-inverted from the call order**: the
crate that runs *last* (`eggup-core`, the local mutation engine) is depended on
by the layers that run *before* it, and it depends on nothing but `sha2` plus a
**Windows-only** `self-replace` edge (deferred deletion of a replaced running
image; the Unix and macOS graphs stay `sha2` only). That is
what keeps the mutation core testable in isolation and free of transport, service
manager, and producer concerns.

## Dependency graph

Derived from the `crates/*/Cargo.toml` manifests. Arrows point from dependent to
dependency (compile-time direction). All 8 crates share workspace source version
`0.2.2`; publication is selective and recorded per milestone.

Core M016 published `eggup-core 0.2.1`; Core M022 later published only `eggup-core 0.2.2` from
source SHA `cdfe0bf0452d64c50da00a9e21c62ad2a0140bff` (checksum
`a0b0dba6035ec7d403ddf0298f1021a5bd544764f9bb4e3011cb31b2dacd614b`). Archive M009 later published only `eggup-archive 0.2.2` from source SHA
`4e8779ed37ca35f3f11857dbcc4aa008e386bf21` (checksum
`67ab697e3af41b3cd3d1ed140f821c68739ec446d2a7782fa26ca4960edc882b`); the registry artifact matches the qualified local package and its Cargo provenance records that SHA. Production source, API, extraction behavior, and runtime dependencies are unchanged. Archive M008 and Acquisition M019 separately published `eggup-archive 0.2.1` and `eggup-acquisition 0.2.1` from
`5a04f68f60c8c3ad6392036fa314ed2749fa572c`. Eggpack M009 separately published `eggup-eggpack 0.2.1`
from `ccb2bfcbbe7645541d43bb4f5fcb801339c319ed` (checksum
`492271d54d9529fcef74bcf354466c1971e102c261e7ceac696ea3746fded795`). Eggfetch M020 separately
published `eggup-eggfetch 0.2.1` from `2a33cfe4712dfb88a823614ee6f6a439ecdf792e` (checksum
`2ca53436f6f12ca3ae0a9d194e81a6af6bf04fadf2d90b49d866359ab9eab2dc`) with `eggfetch-core 0.3.0`; only
`eggup-curl` and `eggup-service` remain at `0.2.0`. M021 updated only the workspace eggup-eggfetch
dependency to 0.4.0 and is hosted-qualified on implementation commit
`8af7db87cf188859ee8b3222aed8f4a6c9b74ed7` (run
[44879536834](https://github.com/eggstack/eggup/actions/runs/44879536834)); the published 0.2.1
package remains on 0.3.0. M021 changed no Eggup package version or published artifact. M024 advances only the workspace adapter implementation dependency to Eggfetch 0.5.0, with unchanged explicit default-off feature policy. Published adapter 0.2.2 remains on ^0.4.0; the source candidate is not a publication. The `0.2.2` source version is shared by all eight workspace crates, but publication is selective.
Core M022 and Archive M009 published Core and Archive. Acquisition Transport M023 published Acquisition
and Eggfetch 0.2.2 from source SHA `cf6fcc1706f353a0c5e4c4d3e0071c482993f974` (checksums
`4000935b1d4d384eaba066c9742e70f91d5cb3dd12618ac3aa79d654e2aab865` and
`f683e0c3b377a1713a5af4a64257f785da24f17771a927c07508b0d73ad35df1`). Eggpack M010 then published only `eggup-eggpack 0.2.2` from source SHA
`c9a7ac0af7ea3f0a090d19fe1fffa817235f0081` (checksum
`f24df78cf088e665dd69db1b319d7168007175ebc1ec5d2df76a069e31242e49`). The registry archive matches
the qualified local package and Cargo provenance records that SHA. Its normalized manifest exact-pins
Core, Archive, and Acquisition at `=0.2.2` and eggpack-manifest at `=0.1.2`; the registry-only
consumer fixture passed, and post-publication run `44988995059` attempt 2 passed all five hosted lanes.
Published Eggpack 0.2.1 remains immutable with `=0.2.1` pins; older 0.2.0 retains its original pins.
Only Curl and Service remain at `0.2.0`. The Core 0.2.1 and 0.2.2 packages include the three existing contract docs; immutable
Core 0.2.0 does not. The earlier 0.2.0 line remains one lockstep train published from a single
source commit because `eggup-acquisition`'s next release is source-breaking and the workspace shares
one version. Publication and registry-only evidence are in the closure records under
`plans/closure/`. The `v0.2.1` tag and Release still point to Core source commit
`b5a989a72dc185b30cd8c0cb67b5110ed03acd86`; selective Archive, Acquisition, and Eggpack publications
did not move that tag. `eggup-transport-footprint` is `publish = false`.


```text
                         eggup-transport-footprint   (publish = false, 3 bins)
                            |            |
        +-------------------+            +----------------+
        |                                         |
   eggup-curl  ------\                    eggup-eggfetch  (eggfetch-core 0.5 + tokio)
                     >-- eggup-acquisition <-----/         (zero dependencies)
                     |   (seam + fixture + composition)
   eggup-eggpack ----+        |         +----- eggup-transport-footprint
   (leaf adapter)           |         |
   |                        |         +---- eggup-service (windows-args; windows-service on win)
   +--> eggup-archive       |
   (tar/zip/flate2/fs_at/   +---- eggup-core  <---- eggup-service
    sha2; dev-dep: core)         (sha2; self-replace on Windows only)
```

In plain dependency order, deepest first:

1. **`eggup-core`** → `sha2` (plus `self-replace` on Windows only). Policy-neutral local mechanics.
2. **`eggup-acquisition`** → *nothing*. Transport-neutral seam, fixtures, composition.
3. **`eggup-eggfetch`** → `eggup-acquisition` + `eggfetch-core` + `tokio` + `futures-util`. Native HTTP adapter.
4. **`eggup-curl`** → `eggup-acquisition` only. External-process adapter, no HTTP/TLS stack.
5. **`eggup-service`** → `eggup-core` + `windows-args` (+ `windows-service` on Windows). Lifecycle adapters.
6. **`eggup-archive`** → `tar`, `zip`, `flate2`, `fs_at`, `sha2` (dev-dep `eggup-core`). Bounded local extraction.
7. **`eggup-eggpack`** → `eggup-core` + `eggup-archive` + `eggup-acquisition` (published 0.2.2 and current workspace source both pin `=0.2.2`; immutable published 0.2.1 retains `=0.2.1`) + `eggpack-manifest =0.1.2`. Leaf producer adapter.
8. **`eggup-transport-footprint`** → `eggup-acquisition` + optional `eggup-curl` / `eggup-eggfetch`. **Non-published** footprint fixtures.

Two consequences worth knowing before reviewing anything:

- **`eggup-core` and `eggup-acquisition` are the only two crates with no
  Eggpack-domain knowledge.** Everything Eggpack-shaped terminates at
  `eggup-eggpack`.
- **`eggup-curl` and `eggup-eggfetch` are interchangeable.** Both implement the
  same `AcquisitionTransport` trait and neither may know about the other.
  Choosing between them is a *footprint and trust* decision, made by the caller —
  which is exactly what `eggup-transport-footprint` exists to measure.

## Module map

`LOC` is source lines under the crate's `src/` directory; `tests` is the count
of `#[test]` functions across the crate's `src/` **and** `tests/` directories
(inline unit tests plus integration targets). All 7
library crates carry `#![forbid(unsafe_code)]` and `#![deny(missing_docs)]` on
their crate root; `eggup-transport-footprint` is the exception — it is
binary-only with no `lib.rs`, so it relies on the workspace lint table for
`unsafe_code` and has no `missing_docs` enforcement
([tooling-governance.md](tooling-governance.md) §3.4).

LOC figures reflect the current checked-in Rust source; test counts are the
number of `#[test]` functions under each crate's `src/` and `tests/` trees.

| Module (crate) | Role | LOC / tests | Key capabilities | Deep dive |
|---|---|---|---|---|
| `eggup-core` | Policy-neutral local mechanics | 7180 / 110 | `InstallPlan` → `Prepared` → `Verified` → `Validated` → `Receipt`; SHA-256 integrity, bounded candidate execution, caller-proven `Absent \| Owned \| Foreign \| Unknown`, `MutationLock` + opt-in `StaleLockVerifier` recovery, locked ownership + staged-digest revalidation, commit/rollback, `commit_with_post_commit`, `InstallPlan::for_current_executable` self-update | [core-transaction.md](core-transaction.md) |
| `eggup-acquisition` | Transport-neutral seam, fixtures, composition | 2229 / 49 | `AcquisitionRequest`, `FetchLimits` + `effective()` = `min(request, adapter)`, `CancelFlag`, `Success \| NotFound` vs hard failure (`InvalidInput`/`Transport`/`Timeout`/`TooLarge`/`Cancelled`/`Io`/`Unavailable`), `AcquisitionTransport`, `FixtureTransport`, `ComposedTransport` + `CompositionPolicy`, exclusive 0600 temp + no-clobber promotion, URL redaction | [acquisition.md](acquisition.md) |
| `eggup-eggfetch` | Native HTTP adapter | 1229 / 30 | `EggfetchConfig::strict()` single policy point (timeout ceilings, redirect bound, explicit `ProxyDecision`, HTTP/1 + Rustls), status classification, streaming artifacts, sync-over-async bridge, category-only redacted errors | [eggfetch-adapter.md](eggfetch-adapter.md) |
| `eggup-curl` | External curl adapter | 2634 / 38 | `CurlConfig::strict()` single policy point (explicit executable, opt-in PATH discovery, connect/total ceilings, redirect/protocol/proxy explicit, `--disable` against curlrc), direct-process execution with kill/reap, same-request HTTP status capture, private temp + no-clobber promotion | [curl-adapter.md](curl-adapter.md) |
| `eggup-service` | Manager-neutral lifecycle | 11706 / 182 | `ServiceSpec` / `Ownership` / `LifecycleSnapshot`, `ServiceManager` + `TestDoubleManager`, `SystemExecutor` (allowlisted paths, cleared env, bounded I/O), `atomic_write_definition`, systemd / launchd / cron / Windows SCM adapters, `commit_with_lifecycle`, `UpdateRuntimeDisposition` + `plan_unix`/`plan_windows` + `DirectRuntimeControl` + `commit_with_disposition` | [service-lifecycle.md](service-lifecycle.md) |
| `eggup-archive` | Bounded local archive extraction | 3717 / 59 | Explicit tar.gz/zip member allowlists, finite compressed/decompressed budgets, regular-file-only extraction, private root, no-clobber files, streamed SHA-256/size evidence, `ExtractedArchive` → `PersistedExtraction` → `BoundExtraction` handoff, internal `DirectoryGuard` cleanup | [archive-extraction.md](archive-extraction.md) |
| `eggup-eggpack` | Optional Eggpack ReleaseManifest v1 adapter (leaf) | 855 / 71 | `project` / `project_json`, `bind_requests` (tightened byte caps), `default_destinations`, `materialize_artifact_set[_with_destinations]`, direct/bundle installable vs archive extraction-required, `core_plan_for_archive*`, `bind_archive_members`, `install_ids` | [eggpack-adapter.md](eggpack-adapter.md) |
| `eggup-transport-footprint` | Non-published footprint fixtures | 45 / 2 | Three `required-features` binaries — `curl_only`, `eggfetch_only`, `dual` — that pin which transport stacks a consumer links; measures the cost of the transport choice | [transport-footprint.md](transport-footprint.md) |
| tooling + governance | Workspace, verification, planning | — | `scripts/check-local.sh` (fmt/clippy/test/doc/tree + docs truth), CI (stable, MSRV 1.89, Linux systemd, macOS, Windows), workspace lints, `plans/` ADRs + subsystem roadmaps + closure records + registry, and the agent-facing surface (`AGENTS.md` + `.opencode/skills/`) | [tooling-governance.md](tooling-governance.md) |

### Source layout inside the larger crates

- `eggup-core` — `lib.rs` (state machine, facade) + `domain.rs`, `candidate.rs`,
  `transaction.rs`, `stage.rs`, `current_exe.rs`, `integrity.rs`, `lock.rs`,
  `error.rs`, `test_support.rs`, `failure_taxonomy_tests.rs`; six runnable
  `examples/` plus four integration test files (`candidate_deadline.rs`,
  `candidate_stdin.rs`, `current_executable.rs`, `stale_lock_recovery.rs`) that
  drive real running-image replacement and real lock races.
- `eggup-service` — `lib.rs` (neutral model + Unix mechanics),
  `commit_engine.rs` (the single commit-and-rollback engine),
  `disposition.rs` (M006 runtime-authority barrier), `lifecycle_update.rs`
  (lifecycle orchestration over the engine, policy/receipt/error types),
  `windows_scm.rs` (native SCM).
- `eggup-archive` — single `lib.rs`; the extraction, binding, and
  cleanup-guard machinery is large enough that the internal stages are the
  interesting review surface.
- `eggup-eggpack` — single `lib.rs` plus four integration test files
  (`interoperability.rs`, `archive_handoff.rs`, `caller_destinations.rs`,
  `digest_reuse.rs`); integration tests outnumber unit tests, which is the
  right shape for a conformance adapter.

## Two orthogonal axes

Most review confusion in this workspace comes from mixing these up. They are
independent.

**Axis 1 — data flow (what calls what, in order):**

```text
release policy (caller)   NOT in this workspace
  -> eggup-eggpack (optional)        project manifest -> ManifestProjection
  -> eggup-acquisition                AcquisitionRequest -> AcquisitionTransport
       exact URL verbatim, caller bounds, private temp, NotFound vs failure
  -> eggup-eggpack (optional)        materialize_artifact_set -> eggup-core::ArtifactSet
  -> eggup-archive (optional)        verified archive -> declared private extracted members
  -> eggup-core                      prepare -> verify_integrity -> validate -> commit
  -> eggup-service (optional)        quiesce Owned service, commit, restore, post-install check
```

**Axis 2 — the verification ladder ([ADR-0003](../plans/adrs/ADR-0003-verification-layers-and-transport-neutrality.md)):**

| Layer | Question it answers | Owner in this workspace |
|---|---|---|
| Integrity | *Are these bytes the bytes that were hashed?* | `eggup-core` — SHA-256 only |
| Authenticity | *Who vouched for that digest?* | **Nobody.** Deliberately absent. Trust is the caller's |
| Candidate identity | *Does the artifact behave as claimed?* | `eggup-core` — bounded candidate execution, caller-defined validator |

`eggup-archive` sits on the integrity rung: it emits streamed SHA-256/size
evidence for members it extracts, so the caller can bind an extraction to the
digest the producer published without the extractor ever claiming authenticity.

## Cross-cutting invariants

These hold across most of the workspace. When reviewing a diff, check the
invariant, not just the function.

| Invariant | Why | Where enforced |
|---|---|---|
| SHA-256 is **integrity evidence only**; no authenticity or signature claim | Keeps the core usable without a trust root it cannot verify | workspace-wide; stated in every crate's crate docs |
| `Owned` is **never inferred** — it is caller-proven via `OwnershipVerifier` | Prevents clobbering a foreign install | `eggup-core` `commit`; `eggup-service` `require_owned` |
| Foreign / Unknown / flapping ownership **fails closed with a receipt**, not an `Err` | Callers get structured recovery evidence; only lock contention and setup failures are `Err` | `eggup-core` commit/rollback |
| Core never creates live destination parents, and never *decides* that a lock is stale | Avoids unrequested mutation of live install locations | `eggup-core`; `MutationLock::inspect` is read-only and `acquire` never recovers. Recovery is opt-in per commit through a caller-supplied `StaleLockVerifier`, and displaces only the exact observed record |
| Staging is owner-private: `0700` dirs, `0600` files | Other local users cannot read or race the transaction | `eggup-core` stage; `eggup-acquisition` temp helpers |
| No-clobber promotion everywhere bytes land | A partial write never becomes the live artifact | `eggup-acquisition`; `eggup-archive`; `eggup-service` |
| Timeouts are **ceilings**, resolved `min(request, adapter)` | No layer can invent a longer budget than another set | `FetchLimits::effective`, `EggfetchConfig`, `CurlConfig` |
| Errors are **category-only and redacted**; URLs pass through `redact_url` | Credentials and query strings do not leak into logs or receipts | `eggup-acquisition`, both adapters |
| Destructive manager operations require `Owned`; `Foreign`/`Unknown` fail closed | No privilege escalation is implied by an updater | `eggup-service` |
| Manager state and application health are distinct concepts | A running-but-broken service is not "installed correctly" | `eggup-service` `HealthState` vs `LifecycleState` |
| Transport fallback is allowed; **release fallback is never** | Silently swapping a release source would be policy the caller never granted | `eggup-acquisition` `CompositionPolicy` |
| Downloaded bytes are data and are never executed | Candidate execution is a separate, explicit, bounded step | `eggup-acquisition`, adapters |
| No shell interpolation anywhere | Argument vectors are passed as argv, never strings | `eggup-service` `SystemExecutor`, `eggup-curl` |

## Composition paths

Four supported shapes, in increasing Eggpack-specificity:

1. **Plain consumer, no Eggpack.** Acquire bytes with `eggup-acquisition` +
   a transport, build an `eggup_core::ArtifactSet` directly, commit via
   `eggup-core`. The smallest useful Eggup.
2. **Eggpack consumer.** Project the manifest with `eggup-eggpack`, fetch each
   `PlannedAcquisition` through the seam, materialize one `ArtifactSet`, commit
   via `eggup-core`. When the manifest marks an archive installation-required,
   `eggup-archive` materializes its declared members first.
3. **Service-aware consumer.** Wrap a `ValidatedTransaction` with
   `eggup_service::commit_with_lifecycle` for stop → commit → restore
   semantics, and `commit_with_disposition` when the manager (rather than
   Eggup) must own runtime control. Service state and application health stay
   distinct outcomes.
4. **Transport-selection consumer.** Build a `ComposedTransport` over
   `eggup-curl` and/or `eggup-eggfetch` with an explicit `CompositionPolicy`.
   Same request, one fallback axis, no release fallback.

## Boundary rules (what must not cross)

The failure modes this workspace is most protective against, stated as review
checks:

- **`eggup-core` must not gain** transport, service-manager, Eggpack, or
  authenticity-verifier dependencies. Its only dependencies are `sha2` and the
  Windows-only `self-replace` edge.
- **`eggup-acquisition` must not gain** any dependency at all, and must not
  learn release policy (no "try the next version", no mirror logic).
- **Adapters must not coordinate with each other.** `eggup-curl` does not know
  Eggfetch exists; composition lives in the seam, not in an adapter.
- **`eggup-eggpack` is the only crate allowed to touch producer types.** It
  translates release evidence and stops at extraction-required.
- **`eggup-eggpack` stops at extraction-required evidence.** URL policy,
  install-root selection, ownership, permission, and authenticity policy all
  stay caller-owned.
- **No crate may claim crash journaling.** A failed transaction is recoverable
  through receipts and backups, not through an automatic journal replay.

## Deep-dive index (review entry points)

| Deep dive | Module | Use it to review |
|---|---|---|
| [core-transaction.md](core-transaction.md) | `eggup-core` | The state machine, its invariants, every rollback path |
| [acquisition.md](acquisition.md) | `eggup-acquisition` | The seam contract, bounds resolution, temp/promotion safety, fixtures, composition policy |
| [eggfetch-adapter.md](eggfetch-adapter.md) | `eggup-eggfetch` | Native HTTP policy, timeout ceilings, status classification, redaction, streaming |
| [curl-adapter.md](curl-adapter.md) | `eggup-curl` | External-process policy, executable discovery, process lifecycle, protocol/proxy control |
| [service-lifecycle.md](service-lifecycle.md) | `eggup-service` | The neutral model, Unix/Windows adapters, lifecycle composition, runtime disposition |
| [archive-extraction.md](archive-extraction.md) | `eggup-archive` | Bounded allowlisted tar.gz/zip extraction, budgets, extraction→binding handoff |
| [eggpack-adapter.md](eggpack-adapter.md) | `eggup-eggpack` | Manifest projection, request binding, materialization, archive handoff, conformance tests |
| [transport-footprint.md](transport-footprint.md) | `eggup-transport-footprint` | Which transport stack a consumer links, and what that costs |
| [tooling-governance.md](tooling-governance.md) | workspace | Lints, the local verification gate, CI matrix, planning and closure process, release process, and the agent-facing surface (`AGENTS.md` + `.opencode/skills/`) |

Contract-level detail that belongs to no single crate:

- [`crates/eggup-core/docs/domain.md`](../crates/eggup-core/docs/domain.md) — domain preparation rules
- [`crates/eggup-core/docs/verification.md`](../crates/eggup-core/docs/verification.md) — verification ordering, bounded candidates
- [`crates/eggup-core/docs/transaction.md`](../crates/eggup-core/docs/transaction.md) — commit/rollback mechanics

## Where the durable requirements live

- [long-term specification](../plans/000-long-term-specification.md) — normative
- [terminology and domain model](../plans/001-terminology-and-domain-model.md) — normative
- [long-term roadmap](../plans/002-long-term-roadmap.md) — active
- [planning process](../plans/003-planning-process.md) — normative
- [planning registry](../plans/registry.md) — the active control surface
- [subsystem roadmaps](../plans/subsystems/README.md) — one per subsystem
- [ADRs](../plans/adrs/README.md) — accepted decisions, superseded not rewritten
- [closure records](../plans/closure/README.md) — requirement → evidence matrices

Registry snapshot checked against the exact-version crates.io API on 2026-11-22: `eggup-core 0.2.2`
is published and unyanked; `eggup-archive`, `eggup-acquisition`, `eggup-eggfetch`, and
`eggup-eggpack` remain at `0.2.1`; `eggup-curl` and `eggup-service` remain at `0.2.0`. Core M022's
registry proof and checksum are recorded in
[`022-status.md`](../plans/closure/verified-update-core/022-status.md); M016's earlier proof remains
in [`016-status.md`](../plans/closure/verified-update-core/016-status.md). The `v0.2.1` tag still
points at the Core 0.2.1 publication source; no tag or GitHub Release was changed for M022.
`eggup-transport-footprint` is `publish = false` by design and has no registry version. CI never
publishes; releases are manual — see [tooling-governance.md](tooling-governance.md) §8.
