#![forbid(unsafe_code)]

use eggnet_sign::{Algorithm, Context, PublicKey, Signature, SigningKey, VerificationPolicy};
use eggpack_manifest::{ArtifactForm, ReleaseManifest};
use eggup_core::{InstallPlan, IntegrityStatus, PermissionsIntent, VerifiedTransaction};
use eggup_eggpack::{project, ManifestProjection, MAX_MANIFEST_BYTES};
use std::{collections::HashMap, fs, path::Path};

const DOMAIN: &str = "eggup/release-manifest-fixture";
const PRODUCT: &str = "fixture-product";
const RELEASE: &str = "2.3.4";
const REVISION: &str = "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa";
const TARGET: &str = "x86_64-unknown-linux-gnu";
const OTHER_TARGET: &str = "aarch64-apple-darwin";
const ARTIFACT: &str = "fixture-2.3.4-linux";
const MEMBER: &str = "fixture";
const ABC: &str = "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad";
const XYZ: &str = "3608bca1e44ea6c4d268eb6db02260269892c0b42b86bbf1e77a6fa16c3c9282";

fn context() -> Context {
    Context::new(DOMAIN, 1).unwrap()
}

fn manifest() -> String {
    format!(
        r#"{{"schema_version":1,"product_id":"{PRODUCT}","release_id":"{RELEASE}","source_revision":"{REVISION}","targets":[{{"target":"{OTHER_TARGET}","form":{{"kind":"direct","artifact":{{"name":"fixture-2.3.4-macos","size":3,"sha256":"{XYZ}"}},"install":"{MEMBER}"}}}},{{"target":"{TARGET}","form":{{"kind":"direct","artifact":{{"name":"{ARTIFACT}","size":3,"sha256":"{ABC}"}},"install":"{MEMBER}"}}}}]}}"#
    )
}

#[derive(Clone, Copy)]
enum RequiredAlgorithm {
    MlDsa65,
    MlDsa87,
}

impl RequiredAlgorithm {
    fn algorithm(self) -> Algorithm {
        match self {
            Self::MlDsa65 => Algorithm::MlDsa65,
            Self::MlDsa87 => Algorithm::MlDsa87,
        }
    }

    fn policy(self) -> VerificationPolicy {
        match self {
            Self::MlDsa65 => VerificationPolicy::RequireMlDsa65,
            Self::MlDsa87 => VerificationPolicy::RequireMlDsa87,
        }
    }
}

struct TrustedRelease<'a> {
    // These values are selected out of band, never parsed from the candidate.
    algorithm: RequiredAlgorithm,
    key: &'a PublicKey,
    product: &'a str,
    release: &'a str,
    source_revision: &'a str,
    target: &'a str,
}

fn trust(algorithm: RequiredAlgorithm, key: &PublicKey) -> TrustedRelease<'_> {
    TrustedRelease {
        algorithm,
        key,
        product: PRODUCT,
        release: RELEASE,
        source_revision: REVISION,
        target: TARGET,
    }
}

#[derive(Debug, PartialEq, Eq)]
enum Rejected {
    Bound,
    Signature,
    Manifest,
    Identity,
    Unsupported,
    Integrity,
}

// Local fixture-only value: cannot be constructed by checksum evidence.
struct VerifiedManifest {
    projection: ManifestProjection,
}

fn preflight(
    pin: &TrustedRelease<'_>,
    bytes: &[u8],
    signature: Option<&Signature>,
) -> Result<VerifiedManifest, Rejected> {
    if bytes.is_empty() || bytes.len() > MAX_MANIFEST_BYTES.min(eggnet_sign::MAX_MESSAGE_BYTES) {
        return Err(Rejected::Bound);
    }
    let signature = signature.ok_or(Rejected::Signature)?;
    pin.key
        .verify(pin.algorithm.policy(), &context(), bytes, signature)
        .map_err(|_| Rejected::Signature)?;
    let text = std::str::from_utf8(bytes).map_err(|_| Rejected::Manifest)?;
    let parsed = ReleaseManifest::from_json(text).map_err(|_| Rejected::Manifest)?;
    if parsed.product_id != pin.product
        || parsed.release_id != pin.release
        || parsed.source_revision != pin.source_revision
    {
        return Err(Rejected::Identity);
    }
    let selected = parsed.target(pin.target).map_err(|_| Rejected::Identity)?;
    if !matches!(selected.form, ArtifactForm::Direct { .. }) {
        return Err(Rejected::Unsupported);
    }
    let projection = project(&parsed, pin.target).map_err(|_| Rejected::Identity)?;
    if !matches!(&projection, ManifestProjection::Installable { target, .. } if target == pin.target)
    {
        return Err(Rejected::Unsupported);
    }
    Ok(VerifiedManifest { projection })
}

impl VerifiedManifest {
    // No returned authority to select destinations, change policy or commit.
    fn stage_fixture(
        self,
        name: &str,
        path: &Path,
        install_root: &Path,
        selected_destination: &str,
    ) -> Result<VerifiedTransaction, Rejected> {
        let ManifestProjection::Installable {
            product,
            release,
            artifacts,
            ..
        } = &self.projection
        else {
            return Err(Rejected::Unsupported);
        };
        let [artifact] = artifacts.as_slice() else {
            return Err(Rejected::Unsupported);
        };
        if artifact.artifact_name != name {
            return Err(Rejected::Identity);
        }
        let set = self
            .projection
            .materialize_artifact_set_with_destinations(
                HashMap::from([(name.to_owned(), path.to_path_buf())]),
                HashMap::from([(artifact.member_id.clone(), selected_destination.to_owned())]),
                HashMap::from([(artifact.member_id.clone(), PermissionsIntent::Executable)]),
            )
            .map_err(|_| Rejected::Integrity)?;
        InstallPlan::new(product.clone(), release.clone(), install_root, set)
            .and_then(|plan| plan.prepare())
            .and_then(|prepared| prepared.verify_integrity())
            .map_err(|_| Rejected::Integrity)
    }
}

fn assert_refused(result: Result<VerifiedManifest, Rejected>, reason: Rejected) {
    assert!(matches!(result, Err(error) if error == reason));
}

#[test]
fn both_required_algorithms_verify_exact_bytes_in_real_core_stage() {
    for algorithm in [RequiredAlgorithm::MlDsa65, RequiredAlgorithm::MlDsa87] {
        let signing = SigningKey::generate(algorithm.algorithm()).unwrap();
        let key = signing.public_key().unwrap();
        let bytes = manifest();
        let signature = signing.sign(&context(), bytes.as_bytes()).unwrap();
        let verified =
            preflight(&trust(algorithm, &key), bytes.as_bytes(), Some(&signature)).unwrap();
        let temp = tempfile::tempdir().unwrap();
        let root = temp.path().join("install");
        fs::create_dir(&root).unwrap();
        let path = temp.path().join("payload");
        fs::write(&path, b"abc").unwrap();
        let staged = verified
            .stage_fixture(ARTIFACT, &path, &root, "fixture-local")
            .unwrap();
        assert_eq!(staged.product().as_str(), PRODUCT);
        assert_eq!(staged.release().as_str(), RELEASE);
        let member = staged.artifacts().iter().next().unwrap();
        assert_eq!(member.id().as_str(), MEMBER);
        assert_eq!(member.destination(), Path::new("fixture-local"));
        assert_eq!(
            fs::read(staged.staged_path(member.id()).unwrap()).unwrap(),
            b"abc"
        );
        assert_eq!(
            staged.integrity(member.id()).unwrap().status(),
            IntegrityStatus::Verified
        );
        assert!(fs::read_dir(&root).unwrap().next().is_none());
        let stage = staged.stage_root().to_owned();
        drop(staged);
        assert!(!stage.exists());
        assert!(fs::read_dir(&root).unwrap().next().is_none());
    }
}

#[test]
fn malformed_missing_wrong_pin_context_and_downgrade_are_refused() {
    let signing = SigningKey::generate(Algorithm::MlDsa87).unwrap();
    let key = signing.public_key().unwrap();
    let other = SigningKey::generate(Algorithm::MlDsa87)
        .unwrap()
        .public_key()
        .unwrap();
    let bytes = manifest();
    let signature = signing.sign(&context(), bytes.as_bytes()).unwrap();
    assert_refused(
        preflight(
            &trust(RequiredAlgorithm::MlDsa87, &key),
            bytes.as_bytes(),
            None,
        ),
        Rejected::Signature,
    );
    assert_refused(
        preflight(
            &trust(RequiredAlgorithm::MlDsa87, &other),
            bytes.as_bytes(),
            Some(&signature),
        ),
        Rejected::Signature,
    );
    let mut altered = signature.as_bytes().to_vec();
    altered[0] ^= 1;
    let altered = Signature::from_bytes(Algorithm::MlDsa87, &altered).unwrap();
    assert_refused(
        preflight(
            &trust(RequiredAlgorithm::MlDsa87, &key),
            bytes.as_bytes(),
            Some(&altered),
        ),
        Rejected::Signature,
    );
    assert!(Signature::from_bytes(Algorithm::MlDsa87, &signature.as_bytes()[1..]).is_err());
    let wrong_context = signing
        .sign(&Context::new(DOMAIN, 2).unwrap(), bytes.as_bytes())
        .unwrap();
    assert_refused(
        preflight(
            &trust(RequiredAlgorithm::MlDsa87, &key),
            bytes.as_bytes(),
            Some(&wrong_context),
        ),
        Rejected::Signature,
    );
    let wrong_domain = signing
        .sign(&Context::new("other/release", 1).unwrap(), bytes.as_bytes())
        .unwrap();
    assert_refused(
        preflight(
            &trust(RequiredAlgorithm::MlDsa87, &key),
            bytes.as_bytes(),
            Some(&wrong_domain),
        ),
        Rejected::Signature,
    );
    let lower = SigningKey::generate(Algorithm::MlDsa65).unwrap();
    let lower_key = lower.public_key().unwrap();
    let lower_sig = lower.sign(&context(), bytes.as_bytes()).unwrap();
    assert!(preflight(
        &trust(RequiredAlgorithm::MlDsa65, &lower_key),
        bytes.as_bytes(),
        Some(&lower_sig)
    )
    .is_ok());
    assert_refused(
        preflight(
            &trust(RequiredAlgorithm::MlDsa87, &lower_key),
            bytes.as_bytes(),
            Some(&lower_sig),
        ),
        Rejected::Signature,
    );
    let oversized = vec![b' '; MAX_MANIFEST_BYTES + 1];
    assert_refused(
        preflight(
            &trust(RequiredAlgorithm::MlDsa87, &key),
            &oversized,
            Some(&signature),
        ),
        Rejected::Bound,
    );
}

#[test]
fn exact_raw_manifest_and_independent_release_identity_are_required() {
    let signing = SigningKey::generate(Algorithm::MlDsa87).unwrap();
    let key = signing.public_key().unwrap();
    let pin = trust(RequiredAlgorithm::MlDsa87, &key);
    let bytes = manifest();
    let signature = signing.sign(&context(), bytes.as_bytes()).unwrap();
    for changed in [
        bytes.replace(PRODUCT, "another-product"),
        bytes.replace(RELEASE, "2.3.3"),
        bytes.replace(REVISION, "bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb"),
        bytes.replace(TARGET, "x86_64-pc-windows-msvc"),
        bytes.replace(ARTIFACT, "other-artifact"),
        bytes.replace(ABC, XYZ),
        bytes.replace("\"size\":3", "\"size\":4"),
        bytes.replace(MEMBER, "other-member"),
        format!("{bytes}\n"),
    ] {
        assert_ne!(changed, bytes);
        assert_refused(
            preflight(&pin, changed.as_bytes(), Some(&signature)),
            Rejected::Signature,
        );
    }
    // A genuinely signed but wrong release selection is still refused.
    for changed in [
        bytes.replace(PRODUCT, "another-product"),
        bytes.replace(RELEASE, "2.3.3"),
        bytes.replace(REVISION, "bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb"),
        bytes.replace(TARGET, "x86_64-pc-windows-msvc"),
    ] {
        let sig = signing.sign(&context(), changed.as_bytes()).unwrap();
        assert_refused(
            preflight(&pin, changed.as_bytes(), Some(&sig)),
            Rejected::Identity,
        );
    }
    let alias = TrustedRelease {
        target: "linux-x64",
        ..pin
    };
    assert_refused(
        preflight(&alias, bytes.as_bytes(), Some(&signature)),
        Rejected::Identity,
    );
    let bad_schema = bytes.replace("\"schema_version\":1", "\"schema_version\":2");
    let sig = signing.sign(&context(), bad_schema.as_bytes()).unwrap();
    assert_refused(
        preflight(&alias, bad_schema.as_bytes(), Some(&sig)),
        Rejected::Manifest,
    );
}

#[test]
fn correct_manifest_signature_does_not_authenticate_substituted_payload() {
    let signing = SigningKey::generate(Algorithm::MlDsa87).unwrap();
    let key = signing.public_key().unwrap();
    let pin = trust(RequiredAlgorithm::MlDsa87, &key);
    let bytes = manifest();
    let signature = signing.sign(&context(), bytes.as_bytes()).unwrap();
    let temp = tempfile::tempdir().unwrap();
    let root = temp.path().join("install");
    fs::create_dir(&root).unwrap();
    let original = root.join(MEMBER);
    fs::write(&original, b"old fixture").unwrap();
    let path = temp.path().join("payload");
    for (name, payload, expected) in [
        ("fixture-2.3.4-macos", b"xyz".as_slice(), Rejected::Identity),
        (ARTIFACT, b"xyz".as_slice(), Rejected::Integrity),
        (ARTIFACT, b"abcd".as_slice(), Rejected::Integrity),
    ] {
        fs::write(&path, payload).unwrap();
        let verified = preflight(&pin, bytes.as_bytes(), Some(&signature)).unwrap();
        assert!(
            matches!(verified.stage_fixture(name, &path, &root, MEMBER), Err(error) if error == expected)
        );
        assert_eq!(fs::read(&original).unwrap(), b"old fixture");
        assert_eq!(fs::read_dir(temp.path()).unwrap().count(), 2);
    }
}

#[test]
fn genuinely_signed_bundle_and_archive_are_not_promoted_by_direct_fixture() {
    let signing = SigningKey::generate(Algorithm::MlDsa87).unwrap();
    let key = signing.public_key().unwrap();
    for bytes in [
        include_str!("../../fixtures/bundle-manifest.json"),
        include_str!("../../fixtures/archive-manifest.json"),
    ] {
        let parsed = ReleaseManifest::from_json(bytes).unwrap();
        let pin = TrustedRelease {
            algorithm: RequiredAlgorithm::MlDsa87,
            key: &key,
            product: &parsed.product_id,
            release: &parsed.release_id,
            source_revision: &parsed.source_revision,
            target: TARGET,
        };
        let sig = signing.sign(&context(), bytes.as_bytes()).unwrap();
        assert_refused(
            preflight(&pin, bytes.as_bytes(), Some(&sig)),
            Rejected::Unsupported,
        );
    }
}
