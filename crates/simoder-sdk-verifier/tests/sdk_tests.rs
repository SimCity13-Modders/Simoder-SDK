#![forbid(unsafe_code)]

//! Integration tests for Alpha 0.4 `Simoder-SDK` declaration and source conformance.
//!
//! Cross-repository checks read `SIMODER_ROOT` / `SIMODER_BASE_ROOT` only when those
//! environment variables are set; they never infer sibling checkout paths. An unset or
//! empty variable prints an explicit `SKIP:` line and returns; a set but invalid path fails.

use std::fs;
use std::path::{Path, PathBuf};

use simoder_sdk_verifier::{
    SdkVerifyError, compare_member_sets, load_and_validate_contracts_matrix,
    parse_base_mod_manifest, parse_luau_declarations, parse_ts_declarations,
    verify_base_version_conformance, verify_host_api_conformance, verify_matrix_declarations,
    verify_sdk_manifest_and_native_identity,
};

fn sdk_repo_root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .and_then(Path::parent)
        .expect("Simoder-SDK root")
        .to_path_buf()
}

/// Read an optional checkout root from an environment variable.
///
/// An unset or empty variable is an explicit skip, not a sibling-path guess. A set path is
/// rejected by the caller when it lacks the expected file.
fn optional_checkout(name: &str) -> Option<PathBuf> {
    match std::env::var_os(name) {
        None => {
            eprintln!("SKIP: {name} is not set; cross-repository conformance did not run");
            None
        }
        Some(value) if value.is_empty() => {
            eprintln!("SKIP: {name} is empty; cross-repository conformance did not run");
            None
        }
        Some(value) => Some(PathBuf::from(value)),
    }
}

#[test]
fn sdk_manifest_and_native_identity_hashes_match_canonical_files() {
    let sdk_root = sdk_repo_root();
    let manifest = verify_sdk_manifest_and_native_identity(&sdk_root)
        .expect("SDK manifest and Native identity");
    assert_eq!(manifest.version, "0.4.0");
    assert_eq!(manifest.upstream_repository, "SimCity13-Modders/Simoder");
    assert_eq!(
        manifest.upstream_revision,
        "1e89185c3338c9cc0c748e4a7085242506fe890a"
    );
    assert_eq!(manifest.upstream_branch.as_deref(), Some("alpha-v0.4.0"));
    assert_eq!(
        manifest.native_contract,
        "00c98e36f669c6c4f16f7ffd9073130ae9798543b3d0759d7c1937f443e6e236"
    );
    for required in [
        "Luau/simoder.d.luau",
        "Luau/api.d.luau",
        "TypeScript/simoder.d.ts",
        "CONTRACTS.md",
        "contracts-matrix.json",
        "Native/host_ext.h",
        "Native/diagnostic_seams.h",
        "Native/semantic_host.h",
    ] {
        assert!(
            manifest.files.contains_key(required),
            "manifest must pin {required}"
        );
    }
    assert!(
        !manifest.files.contains_key("Luau/base.d.luau"),
        "legacy base.d.luau must not be pinned"
    );
    assert!(
        !manifest.files.contains_key("TypeScript/base.d.ts"),
        "legacy TypeScript base declaration must not be pinned"
    );
}

#[test]
fn alpha_0_4_contracts_matrix_covers_declared_surfaces_and_pins() {
    let sdk_root = sdk_repo_root();
    let matrix =
        load_and_validate_contracts_matrix(&sdk_root).expect("valid contracts-matrix.json");
    assert_eq!(matrix.sdk_version, "0.4.0");
    assert_eq!(matrix.pinned_sources.simoder_base.catalogue_contract, 2);
    assert_eq!(matrix.contracts.len(), 385);

    let simoder = &matrix.pinned_sources.simoder;
    assert_eq!(simoder.repository, "SimCity13-Modders/Simoder");
    assert_eq!(simoder.branch, "alpha-v0.4.0");
    assert_eq!(simoder.revision, "1e89185c3338c9cc0c748e4a7085242506fe890a");
    assert_eq!(simoder.version, "0.4.0");
    assert_eq!(
        simoder.native_contract_sha256,
        "00c98e36f669c6c4f16f7ffd9073130ae9798543b3d0759d7c1937f443e6e236"
    );

    let base = &matrix.pinned_sources.simoder_base;
    assert_eq!(base.repository, "SimCity13-Modders/Simoder-Base");
    assert_eq!(base.branch, "alpha-v0.4.0");
    assert_eq!(base.revision, "fe4c1bd4e522c960b9594009e7d5c7eb2c454ef8");
    // Simoder-Base Alpha 0.4 reports 0.4.0 in mod.toml; the pin records the verified value.
    assert_eq!(base.version, "0.4.0");

    for item in &matrix.contracts {
        assert!(!item.id.is_empty());
        assert!(!item.version.is_empty());
        assert!(!item.owner.is_empty());
        assert!(sdk_root.join(&item.declaration).is_file());
        assert!(
            !item.id.starts_with("base.") && !item.id.starts_with("js.base."),
            "legacy base facade entry remains: {}",
            item.id
        );
    }

    for id in [
        "SimoderModule_SetSettingsApiV2",
        "SimoderModule_SetRendererApiV1",
        "SimoderModule_SetUiActionsApiV1",
        "SdRendererApiV1.request",
        "SdUiActionsApiV1.set",
        "SdUiActionsApiV1.get",
        "SdSettingsApiV2.get_settings",
        "SdSettingsApiV2.set_settings",
        "SdSettingsApiV2.patch_settings",
        "SdSettingsApiV2.reset_settings",
        "SimoderModule_SetDiagnosticSeamsV1",
        "SdDiagnosticSeamsV1.set_layer_overrides",
        "SdDiagnosticSeamsV1.install_render_capture",
        "SdRenderCaptureSinkV1",
        "SdRenderCaptureControlV1.read_surface",
        "SdSemanticHostApiV2",
        "SdSemanticHostApiV2.scoped_game_operation",
        "SdGameOperationPermit",
        "api.settings.patch",
        "api.symbols.resolve",
        "api.hooks.getFunction",
        "js.simoder.hooks.pre",
        "js.simoder.engine.subscribe",
        "simoder.events.emit",
    ] {
        assert!(
            matrix.contracts.iter().any(|entry| entry.id == id),
            "contract matrix is missing {id}"
        );
    }

    let report = verify_matrix_declarations(&sdk_root, &matrix)
        .expect("declarations must match the contract matrix exactly");
    assert_eq!(report.luau_items, 221);
    assert_eq!(report.js_ts_items, 115);
}

#[test]
fn declaration_parsers_detect_missing_and_surplus_0_4_members() {
    let sdk_root = sdk_repo_root();
    let simoder_luau = fs::read_to_string(sdk_root.join("Luau/simoder.d.luau")).unwrap();
    let api_luau = fs::read_to_string(sdk_root.join("Luau/api.d.luau")).unwrap();
    let ts = fs::read_to_string(sdk_root.join("TypeScript/simoder.d.ts")).unwrap();
    let declared_luau = parse_luau_declarations(&[&simoder_luau, &api_luau]);
    let declared_ts = parse_ts_declarations(&ts);

    for required in [
        "api.settings",
        "api.settings.patch",
        "api.hooks.getFunction",
        "api.hooks.GetArg",
        "api.engine.registerRegionEnvironment",
        "api.engine.getRegionEnvironment",
        "api.renderer.refresh",
        "api.props.getVector3",
        "api.symbols.describeTgi",
        "simoder.settings.reset",
        "simoder.symbols.describeProperty",
        "simoder.events.emit",
        "simoder.interfaces.get",
        "simoder.proxy",
    ] {
        assert!(
            declared_luau.contains(required),
            "missing Luau member {required}"
        );
    }
    for required in [
        "simoder.hooks.pre",
        "simoder.hooks.GetReturn",
        "simoder.engine.subscribe",
        "simoder.delayedCalls.add",
        "simoder.assets.toon",
        "simoder.settings.patch",
        "simoder.symbols.resolve",
        "simoder.events.emit",
        "simoder.interfaces.has",
        "simoder.props.setVector3",
    ] {
        assert!(
            declared_ts.contains(required),
            "missing TS member {required}"
        );
    }

    // Negative: dropping the 0.4 settings table from the Base API declaration must surface
    // exactly that missing member through the shared comparison helper.
    let without_settings_table = api_luau.replace("    settings: SimoderBaseSettingsApi,\n", "");
    assert_ne!(without_settings_table, api_luau);
    let mutated_luau = parse_luau_declarations(&[&simoder_luau, &without_settings_table]);
    let err = compare_member_sets("api declarations", &declared_luau, &mutated_luau)
        .expect_err("dropping api.settings must fail conformance");
    assert_eq!(
        err,
        SdkVerifyError::ConformanceMismatch {
            contract: "api declarations".to_string(),
            missing: vec![
                "api.settings".to_string(),
                "api.settings.get".to_string(),
                "api.settings.patch".to_string(),
                "api.settings.reset".to_string(),
                "api.settings.set".to_string(),
                "api.settings.version".to_string(),
            ],
            surplus: Vec::new(),
        }
    );

    // Negative: dropping the standalone TS settings property must be detected.
    let without_ts_settings = ts.replace("    readonly settings: SimoderSettingsApi;\n", "");
    assert_ne!(without_ts_settings, ts);
    let mutated_ts = parse_ts_declarations(&without_ts_settings);
    let expected_ts = declared_ts.clone();
    let err = compare_member_sets("typescript declarations", &expected_ts, &mutated_ts)
        .expect_err("dropping simoder.settings must fail conformance");
    match err {
        SdkVerifyError::ConformanceMismatch {
            missing, surplus, ..
        } => {
            assert!(missing.contains(&"simoder.settings".to_string()));
            assert!(missing.contains(&"simoder.settings.patch".to_string()));
            assert!(surplus.is_empty());
        }
        other => panic!("unexpected error: {other:?}"),
    }
}

#[test]
fn base_manifest_version_matches_matrix_pin_using_simoder_base_root() {
    let sdk_root = sdk_repo_root();
    let Some(base_root) = optional_checkout("SIMODER_BASE_ROOT") else {
        return;
    };
    assert!(
        base_root.join("mod.toml").is_file(),
        "SIMODER_BASE_ROOT must point to a Simoder-Base checkout containing mod.toml: {}",
        base_root.display()
    );
    let manifest = parse_base_mod_manifest(&base_root).expect("parse Base mod.toml");
    assert_eq!(manifest.id, "simoder.base");
    let report = verify_base_version_conformance(&sdk_root, &base_root)
        .expect("Base mod.toml version and identity must match the matrix pin");
    assert_eq!(report.sdk_version, "0.4.0");
    assert_eq!(report.pinned_base_version, report.actual_base_version);
    assert_eq!(report.repository, "SimCity13-Modders/Simoder-Base");
    assert_eq!(report.revision, "fe4c1bd4e522c960b9594009e7d5c7eb2c454ef8");
}

#[test]
fn host_api_declarations_match_pinned_simoder_source_using_simoder_root() {
    let sdk_root = sdk_repo_root();
    let Some(simoder_root) = optional_checkout("SIMODER_ROOT") else {
        return;
    };
    assert!(
        simoder_root
            .join("crates/simoder-d3d9/src/base_bridge/mod.rs")
            .is_file(),
        "SIMODER_ROOT must point to a Simoder checkout with crates/simoder-d3d9/src/base_bridge/mod.rs: {}",
        simoder_root.display()
    );
    let report = verify_host_api_conformance(&sdk_root, &simoder_root)
        .expect("SDK declarations must match the pinned Simoder source");
    assert_eq!(report.simoder_version, "0.4.0");
    assert_eq!(report.semantic_table_version, 7);
    assert!(report.semantic_automation_unconditional);
    assert_eq!(report.symbol_dictionary_version, 2);
    assert_eq!(report.base_api_members, 15);
    assert_eq!(report.simoder_luau_members, 13);
    assert_eq!(report.simoder_js_members, 17);
    assert_eq!(report.simoder_js_hooks_members, 26);
    assert_eq!(report.base_table_methods, 8 + 30 + 3 + 9 + 5 + 31 + 11);
}

#[test]
fn guides_match_alpha_0_4_declarations_without_legacy_claims() {
    let sdk_root = sdk_repo_root();
    let root_readme = fs::read_to_string(sdk_root.join("README.md")).unwrap();
    let luau_readme = fs::read_to_string(sdk_root.join("Luau/README.md")).unwrap();
    let base_api = fs::read_to_string(sdk_root.join("Luau/BASE_API.md")).unwrap();
    let ts_decl = fs::read_to_string(sdk_root.join("TypeScript/simoder.d.ts")).unwrap();

    for guide in [&root_readme, &luau_readme, &base_api] {
        assert!(!guide.contains("SimoderTrafficApi"));
        assert!(!guide.contains("api.traffic"));
        assert!(!guide.contains("base.d.luau"));
        assert!(!guide.contains("TypeScript/base.d.ts"));
        assert!(!guide.contains("TypeScriptToLua"));
    }
    assert!(luau_readme.contains("simoder.d.luau"));
    assert!(luau_readme.contains("api.d.luau"));
    assert!(luau_readme.contains("TypeScript/simoder.d.ts"));
    assert!(luau_readme.contains("`api.uiActions`"));
    assert!(!luau_readme.contains("`game`"));
    assert!(!luau_readme.contains("api.game"));
    assert!(base_api.contains("api-luau-alpha-v1"));
    assert!(base_api.contains("Base-hosted mod"));
    assert!(base_api.contains("Luau-only"));
    assert!(base_api.contains("TypeScript/simoder.d.ts"));

    let matrix = load_and_validate_contracts_matrix(&sdk_root).unwrap();
    for name in [
        "assets",
        "ui",
        "interfaces",
        "windows",
        "devTools",
        "keybinds",
        "i18n",
        "uiActions",
        "engine",
        "hooks",
        "time",
        "renderer",
        "settings",
        "props",
        "symbols",
    ] {
        assert!(
            matrix
                .contracts
                .iter()
                .any(|entry| entry.id == format!("api.{name}")),
            "contract matrix is missing api.{name}"
        );
        assert!(
            base_api.contains(&format!("`api.{name}`")),
            "BASE_API.md must document `api.{name}`"
        );
    }

    // The TS declaration documents hooks on the standalone `simoder.hooks`, while Luau hooks
    // live on the Base `api.hooks` declared in Luau/api.d.luau.
    assert!(ts_decl.contains("readonly hooks: SimoderHooksApi;"));
    assert!(!ts_decl.contains("api.hooks"));
    let api_decl = fs::read_to_string(sdk_root.join("Luau/api.d.luau")).unwrap();
    assert!(api_decl.contains("hooks: SimoderHooksApi,"));
}

#[test]
fn native_compat_manifest_declares_the_frozen_baseline_settings_ext_and_v2_1() {
    let root = sdk_repo_root();
    let raw = fs::read_to_string(root.join("Native/native-compat.json"))
        .expect("Native/native-compat.json");
    let compat: serde_json::Value = serde_json::from_str(&raw).expect("valid native-compat.json");

    assert_eq!(compat["abiMajor"], 2);
    assert_eq!(compat["currentAbiMinor"], 1);
    assert_eq!(
        compat["baselineContractSha256"],
        "00c98e36f669c6c4f16f7ffd9073130ae9798543b3d0759d7c1937f443e6e236"
    );
    assert_eq!(compat["supportedMajors"][0], 2);

    let contracts = compat["contracts"]
        .as_array()
        .expect("contracts must be an array");
    assert_eq!(contracts.len(), 2);
    for entry in contracts {
        assert_eq!(entry["sdkVersion"], "0.4.0");
        assert_eq!(entry["status"], "supported");
    }
    assert!(contracts.iter().any(|entry| {
        entry["abiMajor"] == 2
            && entry["abiMinor"] == 0
            && entry["contractSha256"] == compat["baselineContractSha256"]
    }));
    assert!(contracts.iter().any(|entry| {
        entry["abiMajor"] == 2
            && entry["abiMinor"] == 1
            && entry["baseline"].as_bool().unwrap_or(false)
            && entry["contractSha256"] == compat["baselineContractSha256"]
    }));

    let header = fs::read_to_string(root.join("Native/native_ex.h")).expect("native_ex.h");
    assert!(header.contains("SD_MODULE_DESCRIPTOR_V2EX_SIZE 56u"));
    assert!(header.contains("SdModuleDescriptorV2Ex"));
    let baseline = fs::read_to_string(root.join("Native/native.h")).expect("native.h");
    assert!(baseline.contains("00c98e36f669c6c4f16f7ffd9073130ae9798543b3d0759d7c1937f443e6e236"));

    // Additive SdSettingsApiV2 contract in host_ext.h; the frozen baseline digest is unchanged.
    let host_ext = fs::read_to_string(root.join("Native/host_ext.h")).expect("host_ext.h");
    assert!(host_ext.contains("#define SD_SETTINGS_API_V2_VERSION 1u"));
    assert!(host_ext.contains("typedef struct SdSettingsApiV2"));
    assert!(host_ext.contains("SdModuleSetSettingsApiV2"));
    assert!(host_ext.contains("sizeof(SdSettingsApiV2) == 32"));
    assert!(host_ext.contains("offsetof(SdSettingsApiV2, get_settings) == 16"));
    assert!(host_ext.contains("SdSettingsGetFn"));
    assert!(host_ext.contains("SdSettingsMutateFn"));
    assert!(host_ext.contains("SdSettingsResetFn"));

    // Additive diagnostic seam contract in diagnostic_seams.h; the frozen baseline digest is unchanged.
    let seams =
        fs::read_to_string(root.join("Native/diagnostic_seams.h")).expect("diagnostic_seams.h");
    assert!(seams.contains("SD_DIAGNOSTIC_SEAMS_V1_VERSION 1u"));
    assert!(seams.contains("typedef struct SdDiagnosticSeamsV1"));
    assert!(seams.contains("typedef struct SdRenderCaptureSinkV1"));
    assert!(seams.contains("typedef struct SdRenderCaptureControlV1"));
    assert!(seams.contains("SdModuleSetDiagnosticSeamsV1"));
    assert!(seams.contains("sizeof(SdDiagnosticSeamsV1) == 40"));
    assert!(seams.contains("sizeof(SdRenderCaptureSinkV1) == 64"));
    assert!(seams.contains("sizeof(SdRenderCaptureControlV1) == 24"));

    // The maintained compatibility policy names the same eight-table delivery order.
    let compatibility =
        fs::read_to_string(root.join("Native/compatibility.md")).expect("compatibility.md");
    let compatibility_flat = compatibility
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ");
    assert!(compatibility_flat.contains(
        "SetHostExtV2` → `SetHostHooksV1` → `SetDiagnosticSeamsV1` → `SetObservationApiV2` → `SetSettingsApiV2` → `SetToolApiV2` → `SetRendererApiV1` → `SetUiActionsApiV1`"
    ));
    assert!(compatibility.contains("all eight optional tables"));
    assert!(compatibility.contains("SdDiagnosticSeamsV1"));
    assert!(compatibility.contains("SdSemanticHostApiV2"));
    assert!(compatibility.contains("semantic_host.h"));
    assert!(!compatibility.contains("all five optional"));
    assert!(compatibility.contains("(`0.4.0`, `0.4.1`, ...)"));
}

#[test]
fn maintained_contract_docs_use_machine_pins_and_cover_diagnostic_semantic_contracts() {
    let sdk_root = sdk_repo_root();
    let manifest = verify_sdk_manifest_and_native_identity(&sdk_root).expect("manifest");
    let matrix = load_and_validate_contracts_matrix(&sdk_root).expect("matrix");
    let simoder_pin = manifest.upstream_revision.as_str();
    let base_pin = matrix.pinned_sources.simoder_base.revision.as_str();
    assert_eq!(simoder_pin, matrix.pinned_sources.simoder.revision.as_str());

    for relative in [
        "CONTRACTS.md",
        "README.md",
        "Native/README.md",
        "Luau/BASE_API.md",
    ] {
        let text = fs::read_to_string(sdk_root.join(relative)).unwrap();
        assert!(
            text.contains(simoder_pin),
            "{relative} must cite the machine-pinned Simoder revision {simoder_pin}"
        );
        for stale in [
            "c64104b7a2ba85568b6ea351f53f49ee9f3a7c46",
            "621493a94677e0a4e39aac056f771b404c8344f5",
        ] {
            assert!(
                !text.contains(stale),
                "{relative} still cites stale pin {stale}"
            );
        }
    }
    for relative in ["CONTRACTS.md", "README.md", "Luau/BASE_API.md"] {
        let text = fs::read_to_string(sdk_root.join(relative)).unwrap();
        assert!(
            text.contains(base_pin),
            "{relative} must cite the machine-pinned Simoder-Base revision {base_pin}"
        );
    }

    let contracts = fs::read_to_string(sdk_root.join("CONTRACTS.md")).unwrap();
    for needle in [
        "SetDiagnosticSeamsV1",
        "SdDiagnosticSeamsV1",
        "SdSemanticHostApiV2",
        "SdGameOperationPermit",
        "Native/semantic_host.h",
    ] {
        assert!(
            contracts.contains(needle),
            "CONTRACTS.md must cover {needle}"
        );
    }
    assert!(!contracts.contains("all five optional"));
    assert!(!contracts.contains("developer probes remain Cargo features"));

    let readme = fs::read_to_string(sdk_root.join("README.md")).unwrap();
    assert!(readme.contains("[Native/semantic_host.h](Native/semantic_host.h)"));
    assert!(readme.contains("[Native/diagnostic_seams.h](Native/diagnostic_seams.h)"));

    let header = fs::read_to_string(sdk_root.join("Native/semantic_host.h")).unwrap();
    for needle in [
        "SD_SEMANTIC_HOST_API_V2_SCHEMA_VERSION 7u",
        "sizeof(SdSemanticHostApiV2) == 44",
        "sizeof(SdGameOperationPermit) == 24",
        "offsetof(SdSemanticHostApiV2, eval_ui_js) == 8",
        "offsetof(SdSemanticHostApiV2, scoped_game_operation) == 40",
        "offsetof(SdGameOperationPermit, scope) == 8",
        "offsetof(SdGameOperationPermit, check) == 16",
        "offsetof(SdGameOperationPermit, context) == 20",
    ] {
        assert!(header.contains(needle), "semantic_host.h must pin {needle}");
    }
    for field in [
        "eval_ui_js",
        "log_message",
        "list_mod_tools",
        "invoke_mod_tool",
        "set_mod_enabled",
        "runtime_snapshot",
        "install_debug_tool_overlay",
        "game_operation",
        "scoped_game_operation",
    ] {
        assert!(
            header.contains(field),
            "semantic_host.h must declare {field}"
        );
    }
    for id in [
        "SimoderModule_SetDiagnosticSeamsV1",
        "SdDiagnosticSeamsV1",
        "SdDiagnosticSeamsV1.set_layer_overrides",
        "SdDiagnosticSeamsV1.render_capture",
        "SdRenderCaptureSinkV1",
        "SdRenderCaptureControlV1",
        "SdSemanticHostApiV2",
        "SdSemanticHostApiV2.eval_ui_js",
        "SdSemanticHostApiV2.scoped_game_operation",
        "SdGameOperationPermit",
    ] {
        assert!(
            matrix.contracts.iter().any(|entry| entry.id == id),
            "contract matrix is missing {id}"
        );
    }
    for entry in matrix.contracts.iter().filter(|entry| {
        entry.declaration == "Native/semantic_host.h"
            || entry.declaration == "Native/diagnostic_seams.h"
    }) {
        assert_eq!(
            entry.status,
            simoder_sdk_verifier::ContractStatus::Supported
        );
        assert_eq!(entry.profile, "native-abi-v2");
        assert_eq!(entry.owner, "Simoder");
    }
}
