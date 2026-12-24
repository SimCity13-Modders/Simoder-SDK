//! Compile-time mirror checks for the C header's `sizeof` and `offsetof` assertions.

use core::mem::{align_of, offset_of, size_of};

use simoder_abi::{
    SdContext, SdHandle, SdHeader, SdModuleDescriptorV2, SdModuleDescriptorV2Ex, SdResult, SdState,
};

#[test]
fn pointer_free_structures_match_the_header() {
    assert_eq!(size_of::<SdHeader>(), 8);
    assert_eq!(size_of::<SdHandle>(), 8);
    assert_eq!(size_of::<SdContext>(), 64);
    assert_eq!(size_of::<SdState>(), 40);
    assert_eq!(size_of::<SdResult>(), 4);
    assert_eq!(size_of::<SdModuleDescriptorV2>(), 56);
    assert_eq!(size_of::<SdModuleDescriptorV2Ex>(), 56);
    assert_eq!(align_of::<SdContext>(), 4);
    assert_eq!(align_of::<SdState>(), 4);
}

#[test]
fn context_and_state_offsets_match_the_header() {
    assert_eq!(offset_of!(SdContext, owner), 8);
    assert_eq!(offset_of!(SdContext, principal), 16);
    assert_eq!(offset_of!(SdContext, session), 24);
    assert_eq!(offset_of!(SdContext, epoch), 32);
    assert_eq!(offset_of!(SdContext, revision), 40);
    assert_eq!(offset_of!(SdContext, grant_generation), 48);
    assert_eq!(offset_of!(SdContext, opcode), 56);
    assert_eq!(offset_of!(SdContext, reserved), 60);

    assert_eq!(offset_of!(SdState, epoch), 8);
    assert_eq!(offset_of!(SdState, sequence), 16);
    assert_eq!(offset_of!(SdState, revision), 24);
    assert_eq!(offset_of!(SdState, lifecycle), 32);
    assert_eq!(offset_of!(SdState, readiness_flags), 36);

    assert_eq!(offset_of!(SdModuleDescriptorV2, host_version), 8);
    assert_eq!(offset_of!(SdModuleDescriptorV2, base_contract_version), 12);
    assert_eq!(offset_of!(SdModuleDescriptorV2, contract_sha256), 24);
    assert_eq!(offset_of!(SdModuleDescriptorV2Ex, abi_major), 8);
    assert_eq!(offset_of!(SdModuleDescriptorV2Ex, contract_sha256), 24);
}

#[test]
fn result_codes_match_the_header_enum() {
    let all = [
        SdResult::OK,
        SdResult::INVALID,
        SdResult::VERSION,
        SdResult::STALE,
        SdResult::DENIED,
        SdResult::NOT_READY,
        SdResult::BUSY,
        SdResult::CONFLICT,
        SdResult::CANCELLED,
        SdResult::INDETERMINATE,
        SdResult::RESTART_REQUIRED,
        SdResult::BUFFER_SMALL,
        SdResult::CAPABILITY_UNAVAILABLE,
        SdResult::CONTEXT_EXPIRED,
        SdResult::OPERATION_FAILED,
        SdResult::RESOURCE_LIMIT,
        SdResult::DEADLINE,
    ];
    for (index, result) in all.iter().enumerate() {
        assert_eq!(result.as_raw() as usize, index);
    }
    assert!(SdResult::OK.is_ok());
    assert!(!SdResult::BUSY.is_ok());
    assert_eq!(SdResult::from_raw(16), SdResult::DEADLINE);
}

#[cfg(target_pointer_width = "32")]
#[test]
fn pointer_structures_match_the_x86_header() {
    use core::mem::size_of;

    use simoder_abi::{
        SdBytes, SdCredentialApi, SdDispatchApi, SdHostApiV2, SdLifecycleApi, SdSemanticApi,
        SdSnapshotInfo, SdTaskInfo,
    };

    assert_eq!(size_of::<SdBytes>(), 8);
    assert_eq!(size_of::<SdLifecycleApi>(), 20);
    assert_eq!(size_of::<SdDispatchApi>(), 24);
    assert_eq!(size_of::<SdCredentialApi>(), 20);
    assert_eq!(size_of::<SdTaskInfo>(), 52);
    assert_eq!(size_of::<SdSnapshotInfo>(), 64);
    assert_eq!(size_of::<SdSemanticApi>(), 36);
    assert_eq!(size_of::<SdHostApiV2>(), 32);
    assert_eq!(offset_of!(SdHostApiV2, owner), 8);
    assert_eq!(offset_of!(SdHostApiV2, lifecycle), 16);
    assert_eq!(offset_of!(SdHostApiV2, semantic), 28);
    assert_eq!(offset_of!(SdTaskInfo, revision), 36);

    assert_eq!(size_of::<simoder_abi::SdVehicleDtUpdateApi>(), 16);
    assert_eq!(size_of::<simoder_abi::SdHostExtV2>(), 28);
    assert_eq!(offset_of!(simoder_abi::SdHostExtV2, owner), 8);
    assert_eq!(offset_of!(simoder_abi::SdHostExtV2, log_message), 16);
    assert_eq!(offset_of!(simoder_abi::SdHostExtV2, query_mod_path), 20);
    assert_eq!(offset_of!(simoder_abi::SdHostExtV2, vehicle_dt_update), 24);
    assert_eq!(size_of::<simoder_abi::SdSettingsApiV2>(), 32);
    assert_eq!(offset_of!(simoder_abi::SdSettingsApiV2, owner), 8);
    assert_eq!(offset_of!(simoder_abi::SdSettingsApiV2, get_settings), 16);
    assert_eq!(offset_of!(simoder_abi::SdSettingsApiV2, set_settings), 20);
    assert_eq!(offset_of!(simoder_abi::SdSettingsApiV2, patch_settings), 24);
    assert_eq!(offset_of!(simoder_abi::SdSettingsApiV2, reset_settings), 28);
}

#[cfg(target_pointer_width = "32")]
#[test]
fn semantic_host_table_matches_the_x86_header() {
    use simoder_abi::{SdGameOperationPermit, SdSemanticHostApiV2};

    assert_eq!(size_of::<SdSemanticHostApiV2>(), 44);
    assert_eq!(offset_of!(SdSemanticHostApiV2, header), 0);
    assert_eq!(offset_of!(SdSemanticHostApiV2, eval_ui_js), 8);
    assert_eq!(offset_of!(SdSemanticHostApiV2, log_message), 12);
    assert_eq!(offset_of!(SdSemanticHostApiV2, list_mod_tools), 16);
    assert_eq!(offset_of!(SdSemanticHostApiV2, invoke_mod_tool), 20);
    assert_eq!(offset_of!(SdSemanticHostApiV2, set_mod_enabled), 24);
    assert_eq!(offset_of!(SdSemanticHostApiV2, runtime_snapshot), 28);
    assert_eq!(
        offset_of!(SdSemanticHostApiV2, install_debug_tool_overlay),
        32
    );
    assert_eq!(offset_of!(SdSemanticHostApiV2, game_operation), 36);
    assert_eq!(offset_of!(SdSemanticHostApiV2, scoped_game_operation), 40);
    assert_eq!(size_of::<SdGameOperationPermit>(), 24);
    assert_eq!(offset_of!(SdGameOperationPermit, owner), 0);
    assert_eq!(offset_of!(SdGameOperationPermit, scope), 8);
    assert_eq!(offset_of!(SdGameOperationPermit, check), 16);
    assert_eq!(offset_of!(SdGameOperationPermit, context), 20);
}

#[cfg(target_pointer_width = "64")]
#[test]
fn semantic_host_table_matches_the_x64_host() {
    use simoder_abi::{SdGameOperationPermit, SdSemanticHostApiV2};

    assert_eq!(size_of::<SdSemanticHostApiV2>(), 80);
    assert_eq!(offset_of!(SdSemanticHostApiV2, header), 0);
    assert_eq!(offset_of!(SdSemanticHostApiV2, eval_ui_js), 8);
    assert_eq!(offset_of!(SdSemanticHostApiV2, log_message), 16);
    assert_eq!(offset_of!(SdSemanticHostApiV2, list_mod_tools), 24);
    assert_eq!(offset_of!(SdSemanticHostApiV2, invoke_mod_tool), 32);
    assert_eq!(offset_of!(SdSemanticHostApiV2, set_mod_enabled), 40);
    assert_eq!(offset_of!(SdSemanticHostApiV2, runtime_snapshot), 48);
    assert_eq!(
        offset_of!(SdSemanticHostApiV2, install_debug_tool_overlay),
        56
    );
    assert_eq!(offset_of!(SdSemanticHostApiV2, game_operation), 64);
    assert_eq!(offset_of!(SdSemanticHostApiV2, scoped_game_operation), 72);
    assert_eq!(size_of::<SdGameOperationPermit>(), 32);
    assert_eq!(offset_of!(SdGameOperationPermit, owner), 0);
    assert_eq!(offset_of!(SdGameOperationPermit, scope), 8);
    assert_eq!(offset_of!(SdGameOperationPermit, check), 16);
    assert_eq!(offset_of!(SdGameOperationPermit, context), 24);
}
