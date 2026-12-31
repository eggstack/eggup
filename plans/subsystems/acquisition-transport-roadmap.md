# Acquisition Transport Roadmap

Status: M001-M009 closed; M010 eggup-acquisition 0.1.3 published/closed 2026-10-06 (from `bb8fe41`, run `37525705132`); M011 eggup-eggfetch 0.1.3 published/closed 2026-10-06 (from `bd43683`, run `37527706900`); M012 sub-second deadline test-determinism corrective conditionally closed (hosted run `40008039843`); M013 adapter assertion and failure typing corrective closed (hosted run `40008039843`); M014 adapter capability parity corrective closed 2026-10-23 (hosted run `40062299630`); M015 spawn-failure diagnosability corrective closed (hosted run `40008039843`); M016 adapter publication-coupling corrective closed; M017 published `eggup-acquisition`, `eggup-curl`, and `eggup-eggfetch` 0.2.0 on 2026-10-24 from `b612608` (hosted run `40079833945` green on all five lanes); M018 native fake-curl test helper closed; hosted-qualified in run `44155438351`; M019 eggup-acquisition 0.2.1 published 2026-11-19 from `5a04f68` (checksum `8832b13c…7235d7f7d`), registry-verified and hosted-qualified in run `44591516672`; M020 eggup-eggfetch 0.2.1 published 2026-11-20 from `2a33cfe` (checksum `2ca53436…9eab2dc`); registry-verified and hosted-qualified in run `44698883796` (all five lanes); M021 eggfetch-core 0.4.0 workspace dependency update closed 2026-11-21; hosted-qualified on 8af7db8 in run 44879536834; no Eggup package version change or publication; M022 workspace 0.2.2 source-preparation milestone closed 2026-11-21; local checks and exact-SHA hosted CI run 44925918931 passed on 74aadfe; Eggpack registry packaging remains a separate publication-order gate; no publication; M023 published `eggup-acquisition` then `eggup-eggfetch 0.2.2` from `cf6fcc1706f353a0c5e4c4d3e0071c482993f974` (checksums `4000935b…e2aab865` and `f683e0c3…ad35df1`); registry archives and Cargo provenance match, and hosted run `44985695980` attempt 2 passed all five lanes. M023 is closed; Eggpack M010 is the final publication gate. M024 source-only Eggfetch 0.5.0 update candidate; exact hosted qualification pending.

Long-term references:

- `plans/000-long-term-specification.md#42-acquisition-adapters`
- `plans/000-long-term-specification.md#8-acquisition-safety`
- `plans/000-long-term-specification.md#19-dependency-and-footprint-policy`

Related ADRs:

- `plans/adrs/ADR-0001-layered-mechanism-and-policy-ownership.md`
- `plans/adrs/ADR-0003-verification-layers-and-transport-neutrality.md`

## 1. Purpose and ownership boundary

This subsystem owns bounded byte acquisition adapters. It does not choose releases, versions, fallback sources, destinations, or commit policy.

## 2. Work classification

### Invariants

- core remains transport-free;
- adapters never silently choose fallback;
- redirects/timeouts/proxies/TLS behavior are explicit;
- downloaded artifacts are data, not shell code to execute;
- error output redacts credential-bearing URL material.

### Capabilities

- fetch bounded metadata;
- stream artifacts to an Eggup-owned stage;
- classify not-found versus hard failure;
- run deterministic local fixture tests.

### Infrastructure

- small acquisition trait/seam;
- eggup-eggfetch;
- test transport;
- lightweight external-curl adapter;
- explicit caller-selected transport composition/fallback policy.

### Polish

- progress events;
- richer error categories;
- footprint measurement.

## 3. Non-goals

- release discovery policy;
- SemVer selection;
- Cargo fallback;
- mirrors selected from environment by default;
- automatic retries unless explicitly designed later.

## 4. Current state

M001 and M002 are closed. `eggup-acquisition 0.1.0` and `eggup-eggfetch 0.1.0` are published, and both eggsact and stegoeggo use the shared acquisition path.

M003 closed the original timeout/temp-file/redaction findings and the corrected path remains green in eggsact and stegoeggo.

Post-closure review then found two narrower correctness gaps tracked by M004:

- `FetchLimits::new` validates limits, but the struct fields remain public, so direct struct literals can bypass validation unless each transport revalidates at its trust boundary;
- no-clobber promotion hard-links the complete temp to `dest` and then returns `Err` if unlinking the redundant temp fails, which can report ordinary failure after a complete destination already exists.

M004 is closed. Read-only review of `eggstack/gregg@8b18f9ee16461e3fa0ef0d804ed39ebb9183b727` supplied the real-consumer evidence previously required for M005. M005 is closed and fully cross-platform qualified with corrective M006: hosted run `36169295410` exposed a Windows all-targets test portability failure in `eggup-curl`, corrected by `1c601f2`, with green hosted matrix `36176009068`. Gregg remains untouched.

A 2026-09-26 post-closure audit opened M007 for three boundary defects: fixed-byte Unicode diagnostic truncation, `FetchLimits::max_artifact_bytes = None`, and curl reopening its exclusive temp by pathname. M007 corrected all three. Hosted Windows `curl.exe` loopback tests returned exit 7 (connection refused) for the test server; the Windows lane therefore runs the portable acquisition fixtures and curl process/error-path tests, while network-dependent curl integration tests run on Linux/macOS. No Windows live HTTP result is claimed; see the M007 closure record.

## 5. Target architecture

`eggup-eggfetch` should depend on a stable Eggfetch version with a deliberately narrow feature set. `eggup-curl` should provide the complementary external-process path without embedding an HTTP/TLS implementation.

The acquisition interface should represent operations such as bounded small-body fetch and streamed file download, returning typed status without encoding release policy. A caller-selected composition layer may choose curl, Eggfetch, or a preferred order; transport fallback must remain distinct from release/source fallback, and exact `NotFound` is terminal for the requested URL.

A test adapter/local fixture path must exist so correctness never requires public GitHub.

## 6. Dependency graph

```text
verified-update-core M005 corrected public boundary
          |
          v
M001 acquisition seam + deterministic test adapter
          |
          v
M002 eggup-eggfetch
          |
          +--> first adopters eggsact/stegoeggo [closed]
          |
          v
M003 contract/temp-file hardening corrective [closed]
          |
          v
M004 validated-limits/promotion-state corrective
          |
           +--> broader updater-bearing adoption
           |
           `--> M005 curl adapter + explicit transport composition [closed; qualified with M006]
                     |
                     v
               M006 Windows portability/qualification corrective [closed]
                     |
                     v
M007 boundary safety hardening [CONDITIONALLY CLOSED]
                      |
                      v
                 M008 sub-second deadline truthfulness [CLOSED via run 36222536670]
                      |
                      v
                 M009 eggup-curl 0.1.2 publication [CLOSED; published from b485228]
                      |
                      v
                 M010 eggup-acquisition 0.1.3 publication [READY]
                      |
                      v
                 M011 eggup-eggfetch 0.1.3 publication [BLOCKED ON M010]
```

## 7. Milestones

### M001 — Acquisition seam and fixture transport

Class: infrastructure.

Hard dependency: verified-update-core M005 corrective closure.

Plan: `plans/implementation/acquisition-transport/001-acquisition-seam-and-fixture-transport.md`.

Exit: transport contract can write an acquired artifact into the corrected staging boundary without knowing release policy.

### M002 — Eggfetch acquisition adapter

Class: capability/infrastructure.

Plan: `plans/implementation/acquisition-transport/002-eggfetch-adapter.md`.

Hard dependency: M001 closure.

Exit: strict HTTPS/redirect/proxy/timeout behavior is locally tested and dependency impact measured.

### M003 — Acquisition contract and temporary-file hardening corrective

Class: invariant/corrective.

Plan: `plans/implementation/acquisition-transport/003-contract-and-tempfile-hardening-corrective.md`.

Correct per-request timeout enforcement, exclusive/private temporary files, no-clobber promotion, cleanup ownership, and diagnostic redaction before broader adoption.

### M004 — Validated limits and promotion-state corrective

Class: invariant/corrective.

Plan: `plans/implementation/acquisition-transport/004-validated-limits-and-promotion-state-corrective.md`.

Require boundary revalidation of public `FetchLimits` values and truthful post-promotion terminal state before broader updater-bearing adoption.

### M005 — Curl adapter and explicit transport composition

Class: infrastructure/capability.

Plan: `plans/implementation/acquisition-transport/005-curl-adapter-and-transport-composition.md`.

Hard dependency: M004 closure.

Use Gregg only as read-only behavioral evidence for a mature bounded external-curl path. Add `eggup-curl` plus caller-selected curl/Eggfetch/preferred-fallback composition. Preserve exact `NotFound` as terminal for the requested URL; default composition falls back only when the preferred transport is unavailable, while broader transport-error fallback requires explicit caller policy. Record curl-only, Eggfetch-only, and dual-transport footprint evidence. No Gregg migration occurs in M005.

### M006 — M005 Windows portability and cross-closure qualification corrective

Class: invariant/corrective.

Plan: `plans/implementation/acquisition-transport/006-m005-windows-portability-and-cross-closure-qualification-corrective.md`.

Status: closed; see `plans/closure/acquisition-transport/006-status.md`.

Corrects the Windows `--all-targets` failure caused by Unix-only `PermissionsExt` test support in `eggup-curl`, cleans the Windows-only core import warnings, requires a green hosted matrix, and reconciles M005/M006 closure evidence plus stale roadmap/registry state. Gregg remains read-only and consumer M004 remains unwritten.

### M007 — Boundary safety hardening corrective

Class: invariant/corrective.

Plan: `plans/implementation/acquisition-transport/007-boundary-safety-hardening-corrective.md`.

Status: conditionally closed; see `plans/closure/acquisition-transport/007-status.md`.

Closed the UTF-8 diagnostic, finite artifact-byte-bound, and curl pathname-reopen defects. Windows hosted live-loopback curl evidence remains unavailable and is not claimed.

### M008 — Sub-second deadline truthfulness corrective

Class: invariant/corrective.

Plan: `plans/implementation/acquisition-transport/008-subsecond-deadline-truthfulness-corrective.md`.

Status: closed (hosted-qualified on Archive M001b run `36222536670`); see `plans/closure/acquisition-transport/008-status.md`.

Correct the remaining curl deadline truthfulness defect: effective sub-second connect/total durations are now serialized as locale-independent decimal seconds (microsecond precision, `.` separator, no upward rounding) and the previous one-second timeout-attribution slack is removed. Sub-microsecond positive durations are rejected at validation rather than silently widened. M007 body-streaming/process-cleanup semantics are preserved.

### M009 — eggup-curl 0.1.2 publication

Class: package promotion / downstream unblock.

Plan: `plans/implementation/acquisition-transport/009-eggup-curl-0.1.2-publication.md`.

Status: closed; see `plans/closure/acquisition-transport/009-status.md`.

M009 published `eggup-curl 0.1.2` on 2026-10-04 from release-prep commit
`b485228` (hosted run `37223895075` green on all four lanes), checksum
`79df200f…b465`, with a registry-only external fixture passing 6/6 and a
lockfile showing one registry source per package and no git or path entry. No
`src/` byte changed. No tag was created or moved: `v0.1.1` and `v0.1.2` are
immutable, and the existing GitHub Release `0.1.2` notes were extended rather
than replaced. The M007 Windows hosted live-loopback limitation is retained and
is not upgraded. The publication also delivered the two `0b8cb98` curl fixes
(https redirect downgrade, coincident-ceiling timeout phase), because the crate
was published after that commit.

M009 publishes the already-qualified lightweight external-curl adapter without changing its transport semantics. The immediate downstream trigger is cargo-cleanme Phase 10 self-update, which should consume the registry package instead of copying Gregg's local updater. Publication must prove a registry-only external graph against published `eggup-acquisition`, rerun current Stable/MSRV/macOS/Windows qualification, and retain M007's explicit Windows hosted live-loopback limitation.

M009 does not authorize a Gregg migration, add release-selection policy, or publish `eggup-service` / `eggup-transport-footprint`.

### M010 — eggup-acquisition 0.1.3 publication

Class: package promotion / correctness delivery.

Plan: `plans/implementation/acquisition-transport/010-eggup-acquisition-0.1.3-publication.md`.

Status: closed 2026-10-06; `eggup-acquisition 0.1.3` published from `bb8fe41` (run `37525705132` green on all four lanes); see `plans/closure/acquisition-transport/010-status.md`. Registry-only fixture 4/4, failing 2/4 against the defective published 0.1.2.

Published `eggup-acquisition 0.1.2` came from `02a1d32` on 2026-10-02 and does
not contain the two acquisition fixes that landed afterwards in `0b8cb98`: the
owned `.part` file leaks when permission hardening fails, and
`ComposedTransport` hands the secondary adapter the caller's full `FetchLimits`
instead of the remaining budget, so one composed fetch can run for roughly twice
the caller's documented `total_timeout`. The second is reachable today by any
registry consumer composing two transports. It is pre-existing, is not
introduced by M009, and is recorded in the root `CHANGELOG.md`, the Release
`0.1.2` notes, and the M009 closure record.

M010 republishes the seam as `0.1.3` carrying both fixes, and nothing else. No
`src/` change, no new transport feature, no other crate published.

`eggup-curl 0.1.2` and `eggup-eggfetch 0.1.2` both require `eggup-acquisition
^0.1.0`, so they inherit the fix automatically on the next resolve — the caret
was deliberately kept for exactly this reason. `eggup-eggpack 0.1.2` pins
`=0.1.2` and therefore does **not** inherit it; that exact pin is intentional
from M004, so delivering the fix to adapter consumers is a separate adapter
republication rather than a pin relaxation. M010 records that as its named
follow-on and as a stop condition.

The workspace `version.workspace` bump to `0.1.3` is unavoidable and forces
`eggup-eggpack`'s three `=0.1.2` requirements to be re-pinned so the workspace
resolves; M010 states that bookkeeping explicitly rather than leaving it
implicit.

### M011 — eggup-eggfetch 0.1.3 correctness publication

Class: correctness publication.

Plan: `plans/implementation/acquisition-transport/011-eggup-eggfetch-0.1.3-correctness-publication.md`.

Status: closed 2026-10-06; `eggup-eggfetch 0.1.3` published.

Publish the already-qualified Eggfetch audit fixes: runtime construction returns
typed `Unavailable` instead of panicking, the current-thread runtime is cached
per calling thread without changing sharing auto-traits, and `TooLarge`
reports the actual enforced bound. No API or transport-policy change.

### M012 — sub-second deadline test determinism corrective

Class: test/qualification corrective.

Plan: `plans/implementation/acquisition-transport/012-sub-second-deadline-test-determinism-corrective.md`.

Status: conditionally closed; see `plans/closure/acquisition-transport/012-status.md`. Hosted run `40008039843` (commit `0cb2c53`) is green on all five lanes, but the hosted Stable lane re-observed registry finding 1 in the same test in the spawn mode (`Unavailable("curl spawn failed for https://example.com/x")`), so finding 1 stays open and narrowed.

Two `eggup-curl` tests hold sub-second `FetchLimits` values that are both the
serialization under test and the live wall-clock budget the parent enforces
against a real spawned child, so a correct transport is reported broken on a
loaded host. Reproduced at baseline `9326730` on macOS under load: 3/40 failures
with `Timeout { phase: "total" }` and a reported `0.77s` duration against a 750ms
budget.

M012 is **test-only**. It separates the asserted serialization from the enforced
budget and replaces an absolute `elapsed` ceiling with deadline- and
stall-relative bounds. It must not widen a production deadline, add tolerance,
or retry. M007's Windows live-loopback limitation is unaffected and retained.

### M018 — Native fake-curl test helper

Class: polish / test-qualification corrective.

Plan: `plans/implementation/acquisition-transport/018-native-fake-curl-test-helper.md`.

Status: closed; hosted-qualified in run `44155438351`; see `plans/closure/acquisition-transport/018-status.md`.

Two attempts of hosted run `44024401775` failed Stable in different curl tests
with `ExecutableFileBusy (os error 26)` while spawning the temporary
`#!/bin/sh` fake-curl fixture. M018 replaced that shell-backed test double with
a native helper, preserving argv/environment/body/status assertions without
changing production spawn behavior, adding retries, or adding dependencies.
The focused curl suite, `./scripts/check-local.sh`, and the Rust 1.89 workspace
check passed locally. Hosted run `44155438351` is green on all five lanes —
Stable, MSRV, macOS, Windows, and Linux systemd. Registry finding 1 remains open:
this removes the interpreter exposure from the curl fake-child tests, but the
separate Core fixture and general host-level spawn/resource failures remain
outside scope.

### M023 — eggup-acquisition and eggup-eggfetch 0.2.2 publications

Status: active; Core M022 and Archive M009 are closed, and Archive 0.2.2 is registry-verified. See plans/implementation/acquisition-transport/023-eggup-acquisition-and-eggfetch-0.2.2-publication.md. Publish the zero-dependency seam first for Eggpack's exact pin, then Eggfetch 0.2.2 to deliver the qualified eggfetch-core 0.4.0 update. Curl and Service are not in this selective publication set. No existing tags, GitHub Releases, or PRs are to be changed.

### M024 — Eggfetch 0.5.0 registry dependency update

Status: candidate; exact hosted qualification pending. See [implementation plan](../implementation/acquisition-transport/024-eggfetch-core-0.5.0-dependency-update.md). No publication, package-version change, or transport-policy change.

## 8. Cross-cutting requirements

Transport adapters must preserve bounded body/output behavior, redaction, cancellation cleanup, and partial-file cleanup. Proxy behavior must be explicit rather than inherited accidentally. Transport fallback is never release/source fallback: `NotFound`, verification failure, cancellation, size-limit failure, and staging/promotion failure do not silently select another source.

## 9. Verification strategy

Local HTTP fixtures for redirect, downgrade, 404, 5xx, timeout, truncated body, oversized metadata, proxy misconfiguration, and interrupted download.

## 10. Risks and decision points

Eggfetch version/feature choice may materially affect binary size. Measure rather than assume. Do not fork Eggfetch policy into Eggup without an upstream-level need.

## 11. Completion definition

The subsystem's mechanism path is complete through M008 when current-head hosted Stable/MSRV/macOS/Windows qualification is green, the corrected native Eggfetch and lightweight curl paths satisfy the common bounded acquisition contract and truthful deadline ceilings, caller-selected composition is qualified, core remains transport-neutral, and no medium-or-higher acquisition safety/contract issue remains. M009 is a separate package-promotion gate that makes the already-qualified curl path registry-consumable; it must not reopen transport semantics. M009 closed on 2026-10-04. M010 is the current correctness-delivery publication for the two `0b8cb98` acquisition fixes. M011 follows only to publish the already-qualified Eggfetch audit fixes against the registry-visible 0.1.3 seam. M012 is a test-only qualification corrective: it changes no transport semantics and no packaged behavior, and exists because two deadline tests assert against host scheduling rather than against the contract.

## 12. Milestone status

| Milestone | Status | Implementation plan | Closure record | Blockers |
|---|---|---|---|---|
| M001 | closed | `plans/implementation/acquisition-transport/001-acquisition-seam-and-fixture-transport.md` | `plans/closure/acquisition-transport/001-status.md` | — |
| M002 | closed; post-closure findings fed M003 | `plans/implementation/acquisition-transport/002-eggfetch-adapter.md` | `plans/closure/acquisition-transport/002-status.md` | — |
| M003 | closed; post-closure findings feed M004 | `plans/implementation/acquisition-transport/003-contract-and-tempfile-hardening-corrective.md` | `plans/closure/acquisition-transport/003-status.md` | — |
| M004 | closed | `plans/implementation/acquisition-transport/004-validated-limits-and-promotion-state-corrective.md` | `plans/closure/acquisition-transport/004-status.md` | — |
| M005 | closed; qualified with M006 corrective | `plans/implementation/acquisition-transport/005-curl-adapter-and-transport-composition.md` | `plans/closure/acquisition-transport/005-status.md` | — |
| M006 | closed | `plans/implementation/acquisition-transport/006-m005-windows-portability-and-cross-closure-qualification-corrective.md` | `plans/closure/acquisition-transport/006-status.md` | — |
| M007 | conditionally closed | `plans/implementation/acquisition-transport/007-boundary-safety-hardening-corrective.md` | `plans/closure/acquisition-transport/007-status.md` | Windows hosted runner blocks spawned curl loopback requests; no Windows live-HTTP claim |
| M008 | closed | `plans/implementation/acquisition-transport/008-subsecond-deadline-truthfulness-corrective.md` | `plans/closure/acquisition-transport/008-status.md` | — |
| M009 | closed | `plans/implementation/acquisition-transport/009-eggup-curl-0.1.2-publication.md` | `plans/closure/acquisition-transport/009-status.md` | `eggup-curl 0.1.2` published from `b485228`, run `37223895075` green on all lanes; registry-only fixture 6/6; M007 Windows live-loopback limitation retained |
| M010 | closed | `plans/implementation/acquisition-transport/010-eggup-acquisition-0.1.3-publication.md` | `plans/closure/acquisition-transport/010-status.md` | published from `bb8fe41` (run `37525705132` green); registry-only fixture 4/4 and fails 2/4 against the defective 0.1.2; curl/eggfetch float onto the fix |
| M011 | closed | `plans/implementation/acquisition-transport/011-eggup-eggfetch-0.1.3-correctness-publication.md` | `plans/closure/acquisition-transport/011-status.md` | published from `bd43683` (run `37527706900` green); registry-only fixture 4/4 and aborts the process against 0.1.2 |
| M012 | conditionally closed | `plans/implementation/acquisition-transport/012-sub-second-deadline-test-determinism-corrective.md` | `plans/closure/acquisition-transport/012-status.md` | test-only; no dependency, no publication. Pre-change reproduction 3/40 at load ~62-65. M012's own loaded rerun was 120/120 at load average 337-366 on macOS, and hosted run `40008039843` (commit `0cb2c53`) is green on all five lanes — Stable, MSRV, macOS, Windows, Linux systemd. Outstanding condition: the hosted Stable lane re-observed open finding 1 in the same test, in the spawn mode (`Unavailable("curl spawn failed for https://example.com/x")`), so finding 1 stays open and narrowed and is **not** closed by M012 |
| M013 | closed; hosted-qualified (run `40008039843`) | `plans/implementation/acquisition-transport/013-adapter-assertion-and-failure-typing-corrective.md` | `plans/closure/acquisition-transport/013-status.md` | Closes registry open finding 8 (**medium**). Nine `eggup-curl` tests returned early when their fixture was unavailable, so they reported success while asserting nothing; `AcquisitionError::Io(String)` flattened the underlying `io::Error` with no `source()`. M013 also decided adapter parity (the curl adapter has no user-agent control) and the boundary-constrained truncation-helper consolidation, deferring the parity decision to the named follow-on M014. Source-breaking: `AcquisitionError::Io(String)` became `Io { operation, source }` and the enum now derives `Debug` only. `eggup-acquisition` stays published at `0.1.3`, so the change is unpublished. Hosted-qualified in run `40008039843` (commit `0cb2c53`): all five lanes green — Stable, MSRV, macOS, Windows, Linux systemd; the `#[cfg(not(windows))]` curl tests are excluded on the Windows lane **Published since:** the `0.2.0` train carries this fix — published 2026-10-24 from `b612608`; the published `0.1.x` line still carries the pre-fix state, and registry versions are immutable. |
| M014 | closed; hosted-qualified (run `40062299630`) | `plans/implementation/acquisition-transport/014-adapter-capability-parity-corrective.md` | `plans/closure/acquisition-transport/014-status.md` | Closes the adapter-capability-parity finding deferred by M013: the curl adapter now exposes a caller-settable `User-Agent`, so both adapters offer the same caller capability. The control is placed on `CurlTransport` — a private field plus a fallible constructor — and not on `CurlConfig`, because `CurlConfig`'s public fields make any added field source-breaking for the published `eggup-curl 0.1.2`. The value is validated as an HTTP field value (no C0 or C1 controls, no leading or trailing space, a 512-byte bound), and a rejection is a terminal `InvalidInput`, so a malformed value can never trigger a composed-transport fallback. The default stays unset, so the published adapter's observable wire behavior does not change. Parity is capability parity, not placement parity and not default-value parity. Unpublished; `eggup-curl` stays published at `0.1.2` **Published since:** the `0.2.0` train carries this fix — published 2026-10-24 from `b612608`; the published `0.1.x` line still carries the pre-fix state, and registry versions are immutable. |
| M015 | closed; hosted-qualified (run `40008039843`) | `plans/implementation/acquisition-transport/015-spawn-failure-diagnosability-corrective.md` | `plans/closure/acquisition-transport/015-status.md` | The `Unavailable` detail now names the `ErrorKind` and the raw OS code (`curl spawn failed for {redacted}: {kind}[ (os error {code})]`), so a spawn failure is attributable instead of cause-free; the variant stays `Unavailable`, so the `ComposedTransport` fallback contract is unchanged. Narrows registry open finding 1 rather than closing it. Hosted-qualified in run `40008039843` (commit `0cb2c53`): all five lanes green — Stable, MSRV, macOS, Windows, Linux systemd. The Windows lane runs a larger set (598 tests in 63 test binaries) than Linux/macOS (483 in 44); that is a platform-set difference, not a coverage gap. Unpublished; `eggup-curl` stays published at `0.1.2` **Published since:** the `0.2.0` train carries this fix — published 2026-10-24 from `b612608`; the published `0.1.x` line still carries the pre-fix state, and registry versions are immutable. |
| M016 | conditionally closed 2026-10-24 | `plans/implementation/acquisition-transport/016-adapter-publication-coupling-corrective.md` | `plans/closure/acquisition-transport/016-status.md` | Records the seam's `0.2.0` publication coupling and corrects the false "non-breaking `0.1.3`" consequence in the adapters' changelogs. The seam's next release is source-breaking, so both adapters must widen `eggup-acquisition` to `0.2`, `eggup-eggpack` must re-pin to `=0.2.0`, and `eggup-transport-footprint` must widen to `0.2`; the workspace is version-lockstep, so the adapters' next versions are `0.2.0`, not `0.1.3`, and a consumer of the seam inherits the source break. A guard reads the declared next release and every dependent's requirement and fails when a dependent neither accepts it nor records the widening. No manifest, version, or publication; the adapters still cannot be packaged, and the publication milestone owns that |
| M017 | closed; hosted-qualified (run `40079833945`) | `plans/implementation/acquisition-transport/017-eggup-acquisition-0.2.0-publication.md` | `plans/closure/acquisition-transport/017-status.md` | Published `eggup-acquisition 0.2.0` (`2ef74b4d…299fc3`), `eggup-curl 0.2.0` (`15cf536f…90d3f7`), and `eggup-eggfetch 0.2.0` (`9fc8f648…658721`) from `b612608`, the publication source commit, with `v0.2.0` and release `0.2.0` created. Three registry-only fixtures resolve all three crates from crates.io with no path, git, or patch source; the eggfetch fixture depends only on `eggup-eggfetch` and proves the seam resolves transitively at `0.2.0`, which closes registry finding 17. The seam's `0.2.0` is source-breaking: `AcquisitionError::Io(String)` became `Io { operation, source }` and the enum derives `Debug` only
| M018 | closed; hosted-qualified (run `44155438351`) | `plans/implementation/acquisition-transport/018-native-fake-curl-test-helper.md` | `plans/closure/acquisition-transport/018-status.md` | Replaces the shell-backed fake-curl child after two Stable attempts in hosted run `44024401775` failed with `ExecutableFileBusy (os error 26)` in different curl tests. Focused suite, local workspace gate, Rust 1.89 check, and all five hosted lanes pass. Test-only; registry finding 1 remains open because the separate Core fixture and general host-level spawn/resource failures remain outside scope; no production change, dependency, API, version, or release change |
| M019 | closed 2026-11-19; registry-verified; hosted-qualified (run `44591516672`) | `plans/implementation/acquisition-transport/019-eggup-acquisition-0.2.1-publication.md` | `plans/closure/acquisition-transport/019-status.md` | Published only `eggup-acquisition 0.2.1` from `5a04f68`; registry checksum `8832b13c…7235d7f7d`; zero published dependencies; exact-pin registry-only fixture passes. Curl and Eggfetch need no republication; v0.2.1 stays on Core. |
| M020 | closed 2026-11-20; registry-verified; hosted-qualified (run `44698883796`) | `plans/implementation/acquisition-transport/020-eggup-eggfetch-0.2.1-publication.md` | `plans/closure/acquisition-transport/020-status.md` | Published only `eggup-eggfetch 0.2.1` from `2a33cfe`; registry checksum `2ca53436…9eab2dc`; exact-SHA CI passed all five lanes; registry-only fixture resolves `eggfetch-core 0.3.0`; tag and Release target were not moved. |
| M021 | closed 2026-11-21; hosted-qualified (run `44879536834`) | `plans/implementation/acquisition-transport/021-eggfetch-core-0.4.0-dependency-update.md` | `plans/closure/acquisition-transport/021-status.md` | Workspace dependency update committed as `8af7db87`; all five hosted lanes passed on the exact SHA. No Eggup package version change or publication. |
| M022 | closed 2026-11-21; hosted-qualified (run `44925918931`) | plans/implementation/acquisition-transport/022-workspace-0.2.2-release-readiness.md | plans/closure/acquisition-transport/022-status.md | Shared version 0.2.2, docs preparation, local checks, and exact-SHA hosted CI passed; Eggpack registry package check still awaits exact-pinned 0.2.2 dependencies on crates.io. M022 closes source preparation, not publication readiness. No publication, tag, or GitHub Release occurred. |
| M023 eggup-acquisition and eggup-eggfetch 0.2.2 publications | closed 2026-11-22; published; registry-verified; hosted-qualified | `plans/implementation/acquisition-transport/023-eggup-acquisition-and-eggfetch-0.2.2-publication.md` | `plans/closure/acquisition-transport/023-status.md` | Acquisition then Eggfetch published from `cf6fcc17`; registry checksums/provenance match; the locked registry-only fixture and all five hosted lanes pass. |
| M024 | candidate; exact hosted qualification pending | `plans/implementation/acquisition-transport/024-eggfetch-core-0.5.0-dependency-update.md` | — | Registry-only workspace dependency update; no publication. |
