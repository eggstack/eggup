# Local release-authentication rehearsal

This standalone, nonpublished test workspace is not a release-authentication
API. It pairs the existing Eggpack v1 parser and Eggup adapter/core with the
unpublished, domain-framed signature crate from the exact EggServe source
commit `2e126d265e925126f35dbd4187ea263acf4814ee`. Its lock is separate
from the product workspace, derived from the existing Eggup lock; existing
resolved package versions and checksums are preserved. Signature provider
AWS-LC uses the upstream pinned non-FIPS configuration.

The separate CI workflow checks out the repositories side by side as
`eggup/` and `eggserve/` and verifies the exact provider source. With the
same layout, run:

```sh
cd eggup
cargo +1.89.0 test --manifest-path crates/eggup-eggpack/tests/release-auth-rehearsal/Cargo.toml --locked
```

The fixture signs exact bounded ReleaseManifest bytes using a deliberately
fixture-only domain and context version. The verifier receives an explicit
required ML-DSA-65 or ML-DSA-87 algorithm, externally selected public key,
product, exact release, source revision and canonical target. It verifies
the raw bytes before parsing, rejects absent signatures without accepting
checksum evidence in their place, and passes only the resulting private
direct-artifact projection to the existing caller-selected destination
adapter and actual core staged-byte integrity check. No commit is attempted:
the verified stage is dropped and the installed files remain untouched.
The tests cover real signatures, key/policy/context mismatches, tampered
manifest and artifact, invalid schema, wrong product/release/target/source,
and fail-closed refusal of bundle/archive forms in this direct-only witness.

This does not define an interoperable production envelope, deploy a trust
root, distribute or revoke keys, implement release freshness/rollback
storage, qualify bundles or extracted archives, prove a signed release
corresponds to reproducible source, change SHA-256, or authorize replacement.
It introduces no production dependency, publication, or full CNSA/FIPS
compliance claim. The fixture's signatures authenticate exactly the
synthetic manifest bytes under its ephemeral selected key; the separate
existing transaction receipt is still integrity-only. A reviewed producer
format and out-of-band key/algorithm policy, artifact digest policy,
rollback rules, and consumer integration remain separate gates.
