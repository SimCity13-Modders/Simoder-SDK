#![forbid(unsafe_code)]

//! Offline declaration, contract-matrix and source conformance checks for Simoder-SDK.
//!
//! The verifier parses the SDK declarations, compares them with the formal contract
//! matrix, reads pinned Simoder/Simoder-Base checkouts when the caller supplies
//! `SIMODER_ROOT` / `SIMODER_BASE_ROOT` (never inferred sibling paths), and reports
//! explicit mismatches. It does not execute the host API builder or Base services.

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::Path;

use crate::matrix::{ContractStatus, ContractsMatrix, SdkVerifyError};

/// Extract declared `simoder.*` and `api.*` members from the Luau definition files.
///
/// Both `Luau/simoder.d.luau` and `Luau/api.d.luau` must be passed together so that
/// shared type blocks (`SimoderSymbolsApi`, `SimoderPropsApi`, `SimoderHooksApi`, ...)
/// resolve for every referencing table. Inline nested tables and referenced definitions are
/// expanded to `prefix.name` and `prefix.name.member` entries.
pub fn parse_luau_declarations(texts: &[&str]) -> BTreeSet<String> {
    struct Block {
        name: String,
        prefix: Option<String>,
        fields: Vec<String>,
    }

    let mut declared = BTreeSet::new();
    let mut definitions: BTreeMap<String, Vec<String>> = BTreeMap::new();
    let mut references: Vec<(String, String)> = Vec::new();

    for text in texts {
        let mut stack: Vec<Block> = Vec::new();
        for raw in text.lines() {
            let trimmed = raw.trim();
            if trimmed.is_empty() || trimmed.starts_with("--") {
                continue;
            }
            if let Some(rest) = trimmed
                .strip_prefix("export type ")
                .or_else(|| trimmed.strip_prefix("type "))
                && let Some(name) = rest.strip_suffix(" = {")
            {
                let name = name.trim();
                if is_identifier(name) {
                    let prefix = if name == "SimoderBaseApi" {
                        Some("api".to_string())
                    } else {
                        None
                    };
                    stack.push(Block {
                        name: name.to_string(),
                        prefix,
                        fields: Vec::new(),
                    });
                    continue;
                }
            }
            if trimmed == "declare simoder: {" {
                stack.push(Block {
                    name: "simoder".to_string(),
                    prefix: Some("simoder".to_string()),
                    fields: Vec::new(),
                });
                continue;
            }
            if trimmed == "}" || trimmed == "}," {
                if let Some(block) = stack.pop()
                    && block.prefix.is_none()
                    && !block.fields.is_empty()
                {
                    definitions.entry(block.name).or_insert(block.fields);
                }
                continue;
            }
            let Some(top) = stack.last_mut() else {
                continue;
            };
            if let Some(rest) = trimmed.strip_suffix('{')
                && let Some(name) = rest.trim_end().strip_suffix(':')
            {
                let name = name.trim();
                if is_identifier(name)
                    && let Some(prefix) = top.prefix.as_deref()
                {
                    let full = format!("{prefix}.{name}");
                    declared.insert(full.clone());
                    stack.push(Block {
                        name: name.to_string(),
                        prefix: Some(full),
                        fields: Vec::new(),
                    });
                    continue;
                }
            }
            let candidate = trimmed.strip_suffix(',').unwrap_or(trimmed).trim();
            if candidate.starts_with('[') || candidate.starts_with('|') {
                continue;
            }
            let Some((name, ty)) = candidate.split_once(':') else {
                continue;
            };
            let name = name.trim();
            if !is_identifier(name) {
                continue;
            }
            if let Some(prefix) = top.prefix.as_deref() {
                let full = format!("{prefix}.{name}");
                declared.insert(full.clone());
                let ty = ty.trim().trim_end_matches('?').trim();
                if is_identifier(ty) {
                    references.push((full, ty.to_string()));
                }
            } else {
                top.fields.push(name.to_string());
            }
        }
    }

    loop {
        let mut changed = false;
        let snapshot = references.clone();
        for (parent, target) in snapshot {
            if !declared.contains(&parent) {
                continue;
            }
            let Some(fields) = definitions.get(&target) else {
                continue;
            };
            for field in fields {
                if declared.insert(format!("{parent}.{field}")) {
                    changed = true;
                }
            }
        }
        if !changed {
            break;
        }
    }
    declared
}

/// Extract declared `simoder.*` members from `TypeScript/simoder.d.ts`.
///
/// Interface members and the nested interfaces referenced by `SimoderApi` properties are
/// expanded to `simoder.field` and `simoder.field.member` entries.
pub fn parse_ts_declarations(text: &str) -> BTreeSet<String> {
    let mut interfaces: BTreeMap<String, Vec<String>> = BTreeMap::new();
    let mut field_types: BTreeMap<(String, String), String> = BTreeMap::new();
    let mut current: Option<String> = None;

    for raw in text.lines() {
        let trimmed = raw.trim();
        if trimmed.is_empty()
            || trimmed.starts_with("//")
            || trimmed.starts_with("/*")
            || trimmed.starts_with('*')
        {
            continue;
        }
        if current.is_none() {
            if let Some(rest) = trimmed.strip_prefix("interface ")
                && let Some(name) = rest.strip_suffix('{')
            {
                let name = name.trim();
                if is_identifier(name) {
                    interfaces.entry(name.to_string()).or_default();
                    current = Some(name.to_string());
                }
            }
            continue;
        }
        let Some(interface_name) = current.clone() else {
            continue;
        };
        if trimmed == "}" {
            current = None;
            continue;
        }
        if trimmed.starts_with('[') {
            continue;
        }
        let mut member_text = trimmed;
        let readonly = member_text.starts_with("readonly ");
        if let Some(rest) = member_text.strip_prefix("readonly ") {
            member_text = rest.trim_start();
        }
        let name_end = member_text
            .find(|ch: char| !(ch.is_ascii_alphanumeric() || ch == '_'))
            .unwrap_or(member_text.len());
        if name_end == 0 {
            continue;
        }
        let member = &member_text[..name_end];
        let rest = member_text[name_end..].trim_start();
        let is_member = rest.starts_with(':') || rest.starts_with('(') || rest.starts_with('<');
        if !is_member {
            continue;
        }
        interfaces
            .entry(interface_name.clone())
            .or_default()
            .push(member.to_string());
        if readonly && let Some(after) = rest.strip_prefix(':') {
            let ty = after.trim().trim_end_matches(';').trim();
            if is_identifier(ty) {
                field_types.insert((interface_name, member.to_string()), ty.to_string());
            }
        }
    }

    let mut declared = BTreeSet::new();
    let api_members = interfaces.get("SimoderApi").cloned().unwrap_or_default();
    for member in &api_members {
        declared.insert(format!("simoder.{member}"));
        if let Some(target) = field_types.get(&("SimoderApi".to_string(), member.clone()))
            && let Some(subs) = interfaces.get(target)
        {
            for sub in subs {
                declared.insert(format!("simoder.{member}.{sub}"));
            }
        }
    }
    declared
}

/// Report from comparing every formal contract entry to the parsed declarations.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DeclarationCoverageReport {
    /// Number of declared Luau members across the standalone and Base profiles.
    pub luau_items: usize,
    /// Number of declared TypeScript/JavaScript members.
    pub js_ts_items: usize,
}

/// Verify that the parsed Luau and TypeScript declarations match the contract matrix exactly.
pub fn verify_matrix_declarations(
    sdk_root: &Path,
    matrix: &ContractsMatrix,
) -> Result<DeclarationCoverageReport, SdkVerifyError> {
    let simoder_luau = read_text(&sdk_root.join("Luau/simoder.d.luau"))?;
    let api_luau = read_text(&sdk_root.join("Luau/api.d.luau"))?;
    let ts = read_text(&sdk_root.join("TypeScript/simoder.d.ts"))?;
    let declared_luau = parse_luau_declarations(&[&simoder_luau, &api_luau]);
    let declared_ts = parse_ts_declarations(&ts);

    let mut expected_luau = BTreeSet::new();
    let mut expected_ts = BTreeSet::new();
    for entry in &matrix.contracts {
        if entry.status != ContractStatus::Supported {
            continue;
        }
        match entry.profile.as_str() {
            "simoder-luau-v1" | "api-luau-alpha-v1" => {
                expected_luau.insert(entry.id.clone());
            }
            "js-ts-beta-v1" => {
                expected_ts.insert(
                    entry
                        .id
                        .strip_prefix("js.")
                        .unwrap_or(&entry.id)
                        .to_string(),
                );
            }
            _ => {}
        }
    }
    compare_member_sets("luau declarations", &expected_luau, &declared_luau)?;
    compare_member_sets("typescript declarations", &expected_ts, &declared_ts)?;
    Ok(DeclarationCoverageReport {
        luau_items: declared_luau.len(),
        js_ts_items: declared_ts.len(),
    })
}

/// Parsed `mod.toml` metadata for a Simoder-Base checkout.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BaseModManifest {
    /// Canonical module identifier (`simoder.base`).
    pub id: String,
    /// Mod metadata version reported at the pinned commit.
    pub version: String,
}

/// Parse `[metadata] id` and `version` from a Simoder-Base `mod.toml`.
pub fn parse_base_mod_manifest(base_root: &Path) -> Result<BaseModManifest, SdkVerifyError> {
    let text = read_text(&base_root.join("mod.toml"))?;
    let id = parse_toml_section_string(&text, "metadata", "id").ok_or_else(|| {
        SdkVerifyError::Io("Simoder-Base mod.toml has no [metadata] id".to_string())
    })?;
    let version = parse_toml_section_string(&text, "metadata", "version").ok_or_else(|| {
        SdkVerifyError::Io("Simoder-Base mod.toml has no [metadata] version".to_string())
    })?;
    Ok(BaseModManifest { id, version })
}

/// Report from comparing the Simoder-Base `mod.toml` version to the matrix pin.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BaseVersionReport {
    /// SDK version recorded by the matrix.
    pub sdk_version: String,
    /// Pinned Simoder-Base version from the matrix.
    pub pinned_base_version: String,
    /// Version found in the checked-out Simoder-Base `mod.toml`.
    pub actual_base_version: String,
    /// Module identifier found in the checked-out `mod.toml`.
    pub base_mod_id: String,
    /// Pinned Simoder-Base repository slug.
    pub repository: String,
    /// Pinned Simoder-Base revision.
    pub revision: String,
}

/// Verify the real Simoder-Base `mod.toml` version and identity against the matrix pin.
pub fn verify_base_version_conformance(
    sdk_root: &Path,
    base_root: &Path,
) -> Result<BaseVersionReport, SdkVerifyError> {
    let matrix = crate::matrix::load_and_validate_contracts_matrix(sdk_root)?;
    let manifest = parse_base_mod_manifest(base_root)?;
    let pinned = &matrix.pinned_sources.simoder_base;
    if manifest.id != "simoder.base" {
        return Err(SdkVerifyError::PinMismatch(format!(
            "Simoder-Base mod.toml id '{}' is not 'simoder.base'",
            manifest.id
        )));
    }
    if manifest.version != pinned.version {
        return Err(SdkVerifyError::PinMismatch(format!(
            "Simoder-Base mod.toml version '{}' does not match matrix pin '{}'",
            manifest.version, pinned.version
        )));
    }
    Ok(BaseVersionReport {
        sdk_version: matrix.sdk_version,
        pinned_base_version: pinned.version.clone(),
        actual_base_version: manifest.version,
        base_mod_id: manifest.id,
        repository: pinned.repository.clone(),
        revision: pinned.revision.clone(),
    })
}

/// Members and production facts extracted from a pinned Simoder checkout.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HostApiSurface {
    /// Top-level `api.*` tables created by `build_mod_api_table` (plus `api.assets`).
    pub base_api_members: BTreeSet<String>,
    /// Host-builder method names per host-built API table.
    pub base_table_methods: BTreeMap<String, BTreeSet<String>>,
    /// Top-level `simoder` members installed in the standalone Luau VM.
    pub simoder_luau_members: BTreeSet<String>,
    /// Top-level `simoder` members installed in the standalone JS/TS VM.
    pub simoder_js_members: BTreeSet<String>,
    /// Members of the JS/TS `simoder.hooks` table.
    pub simoder_js_hooks_members: BTreeSet<String>,
    /// Advertised semantic table version.
    pub semantic_table_version: u32,
    /// Whether the semantic automation host is compiled without a Cargo feature gate.
    pub semantic_automation_unconditional: bool,
    /// Canonical symbol dictionary version from `simoder-formats`.
    pub symbol_dictionary_version: u32,
    /// `[workspace.package] version` from the Simoder root `Cargo.toml`.
    pub simoder_version: String,
}

/// Report from cross-checking declarations against a pinned Simoder checkout.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HostConformanceReport {
    /// Simoder workspace version checked against the matrix pin.
    pub simoder_version: String,
    /// Semantic table version observed in `win32_semantic_abi.rs`.
    pub semantic_table_version: u32,
    /// True when the automation host is compiled into every build.
    pub semantic_automation_unconditional: bool,
    /// Symbol dictionary version observed in `simoder-formats`.
    pub symbol_dictionary_version: u32,
    /// Number of verified host-built `api` tables.
    pub base_api_members: usize,
    /// Number of verified host-built API table methods.
    pub base_table_methods: usize,
    /// Number of verified standalone Luau `simoder` members.
    pub simoder_luau_members: usize,
    /// Number of verified standalone JS/TS `simoder` members.
    pub simoder_js_members: usize,
    /// Number of verified JS/TS `simoder.hooks` members.
    pub simoder_js_hooks_members: usize,
}

/// Read the pinned Simoder checkout and extract the declared host API surface.
pub fn inspect_host_api_surface(simoder_root: &Path) -> Result<HostApiSurface, SdkVerifyError> {
    let base_bridge = simoder_root.join("crates/simoder-d3d9/src/base_bridge");
    let scripting_vm = simoder_root.join("crates/simoder-scripting/src/vm");

    let mod_rs = read_text(&base_bridge.join("mod.rs"))?;
    // Only the top-level table built by `build_mod_api_table`; nested builder tables (for example
    // `build_ui_actions_api`) use a local `api.set(...)` too and must not be read as top-level members.
    let api_table_src = mod_rs
        .split("fn initialize_mod")
        .nth(1)
        .and_then(|rest| rest.split("fn build_ui_actions_api").next())
        .unwrap_or(&mod_rs);
    let base_api_members: BTreeSet<String> = collect_member_names(api_table_src, "api");

    let settings_src = read_text(&base_bridge.join("settings_bindings.rs"))?;
    let renderer_src = read_text(&base_bridge.join("renderer_bindings.rs"))?;
    let time_src = read_text(&base_bridge.join("time_bindings.rs"))?;
    let props_src = read_text(&base_bridge.join("prop_bindings.rs"))?;
    let bindings_src = read_text(&base_bridge.join("bindings.rs"))?;
    let hooks_src = read_text(&base_bridge.join("hook_bindings.rs"))?;

    let mut base_table_methods: BTreeMap<String, BTreeSet<String>> = BTreeMap::new();
    base_table_methods.insert(
        "settings".to_string(),
        collect_member_names(&settings_src, "table"),
    );
    base_table_methods.insert(
        "renderer".to_string(),
        collect_member_names(&renderer_src, "table"),
    );
    base_table_methods.insert("time".to_string(), collect_member_names(&time_src, "time"));
    base_table_methods.insert(
        "engine".to_string(),
        collect_member_names(&bindings_src, "engine"),
    );

    let mut props_methods = collect_member_names(&props_src, "table");
    for name in prop_typed_helpers() {
        require_literal(&props_src, name, "prop_bindings.rs", "typed PROP helper")?;
        props_methods.insert(name.to_string());
    }
    base_table_methods.insert("props".to_string(), props_methods);

    let mut hooks_methods = collect_member_names(&hooks_src, "hooks");
    for name in [
        "pre", "post", "override", "GetArg", "SetArg", "Next", "Block",
    ] {
        require_literal(&hooks_src, name, "hook_bindings.rs", "api.hooks member")?;
        hooks_methods.insert(name.to_string());
    }
    base_table_methods.insert("hooks".to_string(), hooks_methods);

    let symbols_src = read_text(&scripting_vm.join("symbols/luau.rs"))?;
    let mut symbols_methods = collect_member_names(&symbols_src, "table");
    for name in symbol_namespace_names() {
        let needle = format!("(\"{name}\", &namespaces.");
        if !symbols_src.contains(&needle) {
            return Err(SdkVerifyError::PinMismatch(format!(
                "symbols/luau.rs no longer builds namespace '{name}'"
            )));
        }
        symbols_methods.insert(name.to_string());
    }
    base_table_methods.insert("symbols".to_string(), symbols_methods);

    let luau_rs = read_text(&scripting_vm.join("luau.rs"))?;
    let luau_cross = read_text(&scripting_vm.join("luau_cross_mod.rs"))?;
    let js_rs = read_text(&scripting_vm.join("js.rs"))?;
    let js_cross = read_text(&scripting_vm.join("js_cross_mod.rs"))?;
    let js_hooks_src = read_text(&scripting_vm.join("native_hooks_js.rs"))?;
    let settings_vm = read_text(&scripting_vm.join("settings.rs"))?;
    let api_extensions = read_text(&scripting_vm.join("api_extensions.rs"))?;

    let mut simoder_luau_members = collect_member_names(&luau_rs, "simoder");
    simoder_luau_members.extend(collect_member_names(&luau_cross, "simoder"));
    simoder_luau_members.extend(collect_member_names(&settings_vm, "simoder"));
    simoder_luau_members.extend(collect_member_names(&api_extensions, "simoder"));

    let mut simoder_js_members = collect_member_names(&js_rs, "simoder");
    simoder_js_members.extend(collect_member_names(&js_cross, "simoder"));
    simoder_js_members.extend(collect_member_names(&js_hooks_src, "simoder"));
    simoder_js_members.extend(collect_member_names(&settings_vm, "simoder"));
    simoder_js_members.extend(collect_member_names(&api_extensions, "simoder"));

    let mut simoder_js_hooks_members = collect_member_names(&js_hooks_src, "hooks");
    for name in [
        "pre",
        "post",
        "override",
        "PreHook",
        "PostHook",
        "OverrideFunction",
        "GetReturn",
        "GetArg",
        "SetArg",
        "Next",
        "Block",
    ] {
        require_literal(
            &js_hooks_src,
            name,
            "native_hooks_js.rs",
            "simoder.hooks member",
        )?;
        simoder_js_hooks_members.insert(name.to_string());
    }

    let semantic_src =
        read_text(&simoder_root.join("crates/simoder-d3d9/src/win32_semantic_abi.rs"))?;
    let semantic_table_version =
        parse_version_after(&semantic_src, "SEMANTIC_HOST_API_V2", "version:").ok_or_else(
            || {
                SdkVerifyError::PinMismatch(
                    "win32_semantic_abi.rs does not expose an explicit semantic table version"
                        .to_string(),
                )
            },
        )?;
    for needle in [
        "version: 7",
        "game_operation: Some(",
        "scoped_game_operation: Some(",
    ] {
        if !semantic_src.contains(needle) {
            return Err(SdkVerifyError::PinMismatch(format!(
                "win32_semantic_abi.rs no longer contains the v7 automation-host projection '{needle}'"
            )));
        }
    }
    let root_cargo = read_text(&simoder_root.join("Cargo.toml"))?;
    let d3d9_cargo = read_text(&simoder_root.join("crates/simoder-d3d9/Cargo.toml"))?;
    let semantic_automation_unconditional =
        !root_cargo.contains("game-automation") && !d3d9_cargo.contains("game-automation");

    let symbols_mod =
        read_text(&simoder_root.join("crates/simoder-formats/src/symbol_dictionary/mod.rs"))?;
    let symbol_dictionary_version =
        parse_u32_after(&symbols_mod, "SYMBOL_DICTIONARY_VERSION: u32 =").ok_or_else(|| {
            SdkVerifyError::PinMismatch(
                "symbol_dictionary/mod.rs does not declare SYMBOL_DICTIONARY_VERSION".to_string(),
            )
        })?;
    let simoder_version = parse_toml_section_string(&root_cargo, "workspace.package", "version")
        .ok_or_else(|| {
            SdkVerifyError::PinMismatch(
                "Simoder Cargo.toml has no [workspace.package] version".to_string(),
            )
        })?;

    Ok(HostApiSurface {
        base_api_members,
        base_table_methods,
        simoder_luau_members,
        simoder_js_members,
        simoder_js_hooks_members,
        semantic_table_version,
        semantic_automation_unconditional,
        symbol_dictionary_version,
        simoder_version,
    })
}

/// Cross-check SDK declarations and matrix pins against the pinned Simoder checkout.
pub fn verify_host_api_conformance(
    sdk_root: &Path,
    simoder_root: &Path,
) -> Result<HostConformanceReport, SdkVerifyError> {
    let matrix = crate::matrix::load_and_validate_contracts_matrix(sdk_root)?;
    let surface = inspect_host_api_surface(simoder_root)?;
    let pinned = &matrix.pinned_sources.simoder;

    if surface.simoder_version != pinned.version {
        return Err(SdkVerifyError::PinMismatch(format!(
            "Simoder workspace version '{}' does not match matrix pin '{}'",
            surface.simoder_version, pinned.version
        )));
    }
    if surface.semantic_table_version != 7 {
        return Err(SdkVerifyError::PinMismatch(format!(
            "Simoder semantic table version is {}, expected 7",
            surface.semantic_table_version
        )));
    }
    if !surface.semantic_automation_unconditional {
        return Err(SdkVerifyError::PinMismatch(
            "Simoder still gates the semantic automation host behind a game-automation Cargo feature"
                .to_string(),
        ));
    }
    if surface.symbol_dictionary_version != 2 {
        return Err(SdkVerifyError::PinMismatch(format!(
            "Simoder symbol dictionary version is {}, declarations target 2",
            surface.symbol_dictionary_version
        )));
    }
    verify_semantic_host_declaration(sdk_root, simoder_root)?;

    let simoder_luau = read_text(&sdk_root.join("Luau/simoder.d.luau"))?;
    let api_luau = read_text(&sdk_root.join("Luau/api.d.luau"))?;
    let ts = read_text(&sdk_root.join("TypeScript/simoder.d.ts"))?;
    if !simoder_luau.contains("Simoder canonical symbol dictionary v2 declarations")
        || !ts.contains("Simoder canonical symbol dictionary v2 declarations")
    {
        return Err(SdkVerifyError::PinMismatch(
            "generated symbol declaration blocks are missing or not dictionary v2".to_string(),
        ));
    }
    let declared_luau = parse_luau_declarations(&[&simoder_luau, &api_luau]);
    let declared_ts = parse_ts_declarations(&ts);

    let declared_base_top: BTreeSet<String> = declared_luau
        .iter()
        .filter(|item| item.starts_with("api.") && item.matches('.').count() == 1)
        .map(|item| item.trim_start_matches("api.").to_string())
        .collect();
    compare_member_sets(
        "host-built api members",
        &surface.base_api_members,
        &declared_base_top,
    )?;

    for (table, source_methods) in &surface.base_table_methods {
        let prefix = format!("api.{table}.");
        let declared_methods: BTreeSet<String> = declared_luau
            .iter()
            .filter_map(|item| item.strip_prefix(&prefix).map(str::to_string))
            .filter(|item| !item.contains('.'))
            .collect();
        compare_member_sets(
            &format!("api.{table} methods"),
            source_methods,
            &declared_methods,
        )?;
    }

    let declared_luau_top: BTreeSet<String> = declared_luau
        .iter()
        .filter(|item| item.starts_with("simoder.") && item.matches('.').count() == 1)
        .map(|item| item.trim_start_matches("simoder.").to_string())
        .collect();
    compare_member_sets(
        "standalone Luau simoder members",
        &surface.simoder_luau_members,
        &declared_luau_top,
    )?;

    let declared_js_top: BTreeSet<String> = declared_ts
        .iter()
        .filter(|item| item.starts_with("simoder.") && item.matches('.').count() == 1)
        .map(|item| item.trim_start_matches("simoder.").to_string())
        .collect();
    compare_member_sets(
        "standalone JS/TS simoder members",
        &surface.simoder_js_members,
        &declared_js_top,
    )?;

    let declared_js_hooks: BTreeSet<String> = declared_ts
        .iter()
        .filter_map(|item| item.strip_prefix("simoder.hooks.").map(str::to_string))
        .filter(|item| !item.contains('.'))
        .collect();
    compare_member_sets(
        "JS/TS simoder.hooks members",
        &surface.simoder_js_hooks_members,
        &declared_js_hooks,
    )?;

    Ok(HostConformanceReport {
        simoder_version: surface.simoder_version,
        semantic_table_version: surface.semantic_table_version,
        semantic_automation_unconditional: surface.semantic_automation_unconditional,
        symbol_dictionary_version: surface.symbol_dictionary_version,
        base_api_members: surface.base_api_members.len(),
        base_table_methods: surface.base_table_methods.values().map(BTreeSet::len).sum(),
        simoder_luau_members: surface.simoder_luau_members.len(),
        simoder_js_members: surface.simoder_js_members.len(),
        simoder_js_hooks_members: surface.simoder_js_hooks_members.len(),
    })
}

/// Verify that `Native/semantic_host.h` mirrors the host's `win32_semantic_abi.rs` table.
///
/// Checks the schema version macro, the ordered callback fields of `SdSemanticHostApiV2`
/// against the host's `SdSemanticHostApiV2Raw`, and the four `SdGameOperationPermit` fields
/// against `GameOperationPermitRaw`. This is a static declaration/order check; it does not
/// execute the host.
fn verify_semantic_host_declaration(
    sdk_root: &Path,
    simoder_root: &Path,
) -> Result<(), SdkVerifyError> {
    let header = read_text(&sdk_root.join("Native/semantic_host.h"))?;
    if !header.contains("SD_SEMANTIC_HOST_API_V2_SCHEMA_VERSION 7u") {
        return Err(SdkVerifyError::PinMismatch(
            "Native/semantic_host.h does not declare semantic schema version 7".to_string(),
        ));
    }
    let host = read_text(&simoder_root.join("crates/simoder-d3d9/src/win32_semantic_abi.rs"))?;
    let mut host_cursor = 0usize;
    let mut header_cursor = 0usize;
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
        let host_needle = format!("pub(crate) {field}:");
        let Some(offset) = host[host_cursor..].find(&host_needle) else {
            return Err(SdkVerifyError::PinMismatch(format!(
                "win32_semantic_abi.rs no longer declares semantic callback '{field}' in table order"
            )));
        };
        host_cursor += offset + host_needle.len();
        let header_needle = format!(" {field};");
        let Some(offset) = header[header_cursor..].find(&header_needle) else {
            return Err(SdkVerifyError::PinMismatch(format!(
                "Native/semantic_host.h does not declare semantic callback '{field}' in host table order"
            )));
        };
        header_cursor += offset + header_needle.len();
    }
    for needle in [
        "pub(crate) owner: SdHandle",
        "pub(crate) scope: u64",
        "pub(crate) check:",
        "pub(crate) context: usize",
    ] {
        if !host.contains(needle) {
            return Err(SdkVerifyError::PinMismatch(format!(
                "win32_semantic_abi.rs permit no longer declares '{needle}'"
            )));
        }
    }
    let permit_start = header
        .find("typedef struct SdGameOperationPermit {")
        .ok_or_else(|| {
            SdkVerifyError::PinMismatch(
                "Native/semantic_host.h has no SdGameOperationPermit".to_string(),
            )
        })?;
    let permit_section = header[permit_start..]
        .split("} SdGameOperationPermit;")
        .next()
        .unwrap_or("");
    for field in ["owner", "scope", "check", "context"] {
        if !permit_section.contains(&format!(" {field};")) {
            return Err(SdkVerifyError::PinMismatch(format!(
                "Native/semantic_host.h SdGameOperationPermit is missing field '{field}'"
            )));
        }
    }
    Ok(())
}
/// Compare two member sets and return a conformance mismatch when they differ.
pub fn compare_member_sets(
    contract: &str,
    expected: &BTreeSet<String>,
    actual: &BTreeSet<String>,
) -> Result<(), SdkVerifyError> {
    let missing: Vec<String> = expected.difference(actual).cloned().collect();
    let surplus: Vec<String> = actual.difference(expected).cloned().collect();
    if missing.is_empty() && surplus.is_empty() {
        Ok(())
    } else {
        Err(SdkVerifyError::ConformanceMismatch {
            contract: contract.to_string(),
            missing,
            surplus,
        })
    }
}

/// Collect literal member names assigned through `receiver.set("name"` or `receiver.prop("name"`.
fn collect_member_names(source: &str, receiver: &str) -> BTreeSet<String> {
    let mut found = BTreeSet::new();
    let bytes = source.as_bytes();
    let mut index = 0;
    while let Some(relative) = source[index..].find(receiver) {
        let start = index + relative;
        let mut cursor = start + receiver.len();
        if start > 0 {
            let Some(previous) = source[..start].chars().next_back() else {
                index = cursor;
                continue;
            };
            if previous.is_ascii_alphanumeric() || previous == '_' {
                index = cursor;
                continue;
            }
        }
        cursor = skip_ascii_whitespace(bytes, cursor);
        if bytes.get(cursor) != Some(&b'.') {
            index = cursor;
            continue;
        }
        cursor += 1;
        cursor = skip_ascii_whitespace(bytes, cursor);
        let mut matched = false;
        for call in ["set(", "prop("] {
            if source[cursor..].starts_with(call) {
                cursor += call.len();
                matched = true;
                break;
            }
        }
        if !matched {
            index = cursor;
            continue;
        }
        cursor = skip_ascii_whitespace(bytes, cursor);
        if bytes.get(cursor) != Some(&b'"') {
            index = cursor;
            continue;
        }
        cursor += 1;
        let name_start = cursor;
        while let Some(byte) = bytes.get(cursor) {
            if byte.is_ascii_alphanumeric() || *byte == b'_' || *byte == b'-' {
                cursor += 1;
            } else {
                break;
            }
        }
        if bytes.get(cursor) == Some(&b'"') && cursor > name_start {
            found.insert(source[name_start..cursor].to_string());
        }
        index = cursor + 1;
    }
    found
}

fn skip_ascii_whitespace(bytes: &[u8], mut cursor: usize) -> usize {
    while let Some(byte) = bytes.get(cursor) {
        if byte.is_ascii_whitespace() {
            cursor += 1;
        } else {
            break;
        }
    }
    cursor
}

fn require_literal(
    source: &str,
    name: &str,
    file: &str,
    context: &str,
) -> Result<(), SdkVerifyError> {
    let needle = format!("\"{name}\"");
    if source.contains(&needle) {
        Ok(())
    } else {
        Err(SdkVerifyError::PinMismatch(format!(
            "{file} no longer contains {context} literal '{name}'"
        )))
    }
}

fn prop_typed_helpers() -> &'static [&'static str] {
    &[
        "getFloat",
        "getInt32",
        "getUInt32",
        "getBool",
        "getString",
        "getKey",
        "getVector2",
        "getVector3",
        "getVector4",
        "getColorRgb",
        "getColorRgba",
        "setFloat",
        "setInt32",
        "setUInt32",
        "setBool",
        "setString",
        "setKey",
        "setVector2",
        "setVector3",
        "setVector4",
        "setColorRgb",
        "setColorRgba",
    ]
}

fn symbol_namespace_names() -> &'static [&'static str] {
    &[
        "buildings",
        "resources",
        "props",
        "deposits",
        "types",
        "schema4",
    ]
}

fn read_text(path: &Path) -> Result<String, SdkVerifyError> {
    fs::read_to_string(path)
        .map_err(|error| SdkVerifyError::Io(format!("{}: {error}", path.display())))
}

fn is_identifier(value: &str) -> bool {
    let mut chars = value.chars();
    let Some(first) = chars.next() else {
        return false;
    };
    (first == '_' || first.is_ascii_alphabetic())
        && chars.all(|ch| ch == '_' || ch.is_ascii_alphanumeric())
}

fn parse_toml_section_string(text: &str, section: &str, key: &str) -> Option<String> {
    let mut current = "";
    for raw in text.lines() {
        let line = raw.trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        if line.starts_with('[') && line.ends_with(']') {
            current = line.trim_matches(|ch| ch == '[' || ch == ']');
            continue;
        }
        if current != section {
            continue;
        }
        let Some((name, value)) = line.split_once('=') else {
            continue;
        };
        if name.trim() != key {
            continue;
        }
        let value = value.trim();
        let value = value.split(" #").next().unwrap_or(value).trim();
        return Some(value.trim_matches('"').to_string());
    }
    None
}

fn parse_version_after(source: &str, anchor: &str, key: &str) -> Option<u32> {
    let start = source.find(anchor)?;
    let after_anchor = &source[start + anchor.len()..];
    let key_pos = after_anchor.find(key)?;
    let digits = after_anchor[key_pos + key.len()..].trim_start();
    let end = digits
        .find(|ch: char| !ch.is_ascii_digit())
        .unwrap_or(digits.len());
    digits[..end].parse::<u32>().ok()
}

fn parse_u32_after(source: &str, anchor: &str) -> Option<u32> {
    let start = source.find(anchor)?;
    let digits = source[start + anchor.len()..].trim_start();
    let end = digits
        .find(|ch: char| !ch.is_ascii_digit())
        .unwrap_or(digits.len());
    digits[..end].parse::<u32>().ok()
}
