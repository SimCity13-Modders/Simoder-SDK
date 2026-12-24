#![forbid(unsafe_code)]

//! Validate the immutable native compatibility fixture corpus.

use std::collections::BTreeSet;
use std::fs;
use std::path::{Path, PathBuf};

use sha2::{Digest, Sha256};

fn sdk_root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../..")
        .canonicalize()
        .expect("canonical SDK root")
}

fn is_sha256(value: &str) -> bool {
    value.len() == 64
        && value
            .bytes()
            .all(|byte| byte.is_ascii_digit() || (b'a'..=b'f').contains(&byte))
}

#[test]
fn native_fixtures_are_pinned_and_declare_the_compatibility_matrix() {
    let root = sdk_root();
    let raw = fs::read_to_string(root.join("tests/native-compat/fixtures.json"))
        .expect("tests/native-compat/fixtures.json");
    let manifest: serde_json::Value = serde_json::from_str(&raw).expect("valid fixtures.json");

    assert_eq!(manifest["formatVersion"], 1);
    assert_eq!(
        manifest["contractSha256"],
        "00c98e36f669c6c4f16f7ffd9073130ae9798543b3d0759d7c1937f443e6e236"
    );

    let fixtures = manifest["fixtures"]
        .as_array()
        .expect("fixtures must be an array");
    assert!(fixtures.len() >= 2, "at least v2.0 and v2.1 are required");

    let mut ids = BTreeSet::new();
    for fixture in fixtures {
        let id = fixture["id"].as_str().expect("fixture id");
        assert!(ids.insert(id.to_string()), "duplicate fixture id {id}");

        assert_eq!(fixture["abiMajor"], 2);
        let abi_minor = fixture["abiMinor"].as_u64().expect("abiMinor");
        assert!(abi_minor <= 1, "unexpected ABI minor for {id}");
        assert!(is_sha256(fixture["dllSha256"].as_str().unwrap()));
        assert!(
            fixture["sdkCommit"]
                .as_str()
                .is_some_and(|commit| commit.len() == 40)
        );

        let relative = fixture["dll"].as_str().expect("fixture dll path");
        let relative_path = Path::new(relative);
        assert!(
            relative_path.starts_with("fixtures") && !relative.contains(".."),
            "fixture path must stay under fixtures/: {relative}"
        );
        let dll_path = root.join("tests/native-compat").join(relative_path);
        let bytes = fs::read(&dll_path).expect("fixture DLL must exist");
        assert_eq!(
            bytes.len() as u64,
            fixture["dllBytes"].as_u64().expect("dllBytes")
        );
        assert_eq!(
            hex::encode(Sha256::digest(&bytes)),
            fixture["dllSha256"].as_str().unwrap()
        );

        let exports: BTreeSet<&str> = fixture["exports"]
            .as_array()
            .expect("exports array")
            .iter()
            .map(|value| value.as_str().expect("export name"))
            .collect();
        for required in [
            "SimoderModule_QueryV2",
            "SimoderModule_PrepareV2",
            "SimoderModule_AdmitV2",
            "SimoderModule_QuiesceV2",
            "SimoderModule_DrainV2",
        ] {
            assert!(exports.contains(required), "{id} missing {required}");
        }
        let has_ex = exports.contains("SimoderModule_QueryV2Ex");
        assert_eq!(
            has_ex,
            fixture["hasQueryV2Ex"].as_bool().expect("hasQueryV2Ex")
        );
        assert_eq!(abi_minor == 1, has_ex, "{id} ABI/export mismatch");
        assert_eq!(fixture["expectedStatus"], "accepted");
        assert_eq!(fixture["hostBaseline"], true);
    }

    assert!(fixtures.iter().any(|fixture| fixture["abiMinor"] == 0));
    assert!(fixtures.iter().any(|fixture| fixture["abiMinor"] == 1));
}
