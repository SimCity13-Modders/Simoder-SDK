//! Canonical descriptor negotiation tests.

use simoder_abi::{
    SD_ABI_MAJOR, SD_ABI_MINOR, SD_BASE_CONTRACT_VERSION, SD_CONTRACT_SHA256, SD_HOST_VERSION,
    SD_MODULE_DESCRIPTOR_V2_SIZE, SD_MODULE_DESCRIPTOR_V2EX_SIZE, SdHeader, SdModuleDescriptorV2,
    SdModuleDescriptorV2Ex, SdResult, fill_canonical_descriptor, fill_canonical_descriptor_ex,
    validate_canonical_descriptor, validate_canonical_descriptor_ex,
};

#[test]
fn query_descriptor_starts_empty_and_canonical() {
    let mut descriptor = SdModuleDescriptorV2::new_for_query();
    assert_eq!(descriptor.header.size, SD_MODULE_DESCRIPTOR_V2_SIZE);
    assert_eq!(descriptor.header.version, SD_ABI_MAJOR);
    assert_eq!(descriptor.host_version, 0);
    assert_eq!(descriptor.base_contract_version, 0);
    assert_eq!(descriptor.reserved0, 0);
    assert_eq!(descriptor.reserved1, 0);
    assert_eq!(descriptor.contract_sha256, [0; 32]);

    assert_eq!(fill_canonical_descriptor(&mut descriptor), SdResult::OK);
    assert_eq!(descriptor.host_version, SD_HOST_VERSION);
    assert_eq!(descriptor.base_contract_version, SD_BASE_CONTRACT_VERSION);
    assert_eq!(descriptor.contract_sha256, SD_CONTRACT_SHA256);
    assert_eq!(validate_canonical_descriptor(&descriptor), SdResult::OK);
    assert_eq!(descriptor, SdModuleDescriptorV2::canonical());
}

#[test]
fn zero_header_is_accepted_and_filled() {
    let mut descriptor = SdModuleDescriptorV2::canonical();
    descriptor.header = SdHeader::new(0, 0);
    assert_eq!(fill_canonical_descriptor(&mut descriptor), SdResult::OK);
    assert_eq!(validate_canonical_descriptor(&descriptor), SdResult::OK);
}

#[test]
fn wrong_header_is_rejected_without_mutation() {
    let mut descriptor = SdModuleDescriptorV2::new_for_query();
    descriptor.header = SdHeader::new(64, SD_ABI_MAJOR);
    let before = descriptor;
    assert_eq!(
        fill_canonical_descriptor(&mut descriptor),
        SdResult::VERSION
    );
    assert_eq!(descriptor, before);

    let mut descriptor = SdModuleDescriptorV2::new_for_query();
    descriptor.header = SdHeader::new(SD_MODULE_DESCRIPTOR_V2_SIZE, 3);
    let before = descriptor;
    assert_eq!(
        fill_canonical_descriptor(&mut descriptor),
        SdResult::VERSION
    );
    assert_eq!(descriptor, before);
}

#[test]
fn validation_rejects_each_identity_mismatch() {
    let canonical = SdModuleDescriptorV2::canonical();
    assert_eq!(validate_canonical_descriptor(&canonical), SdResult::OK);

    let mut descriptor = canonical;
    descriptor.header.size = 55;
    assert_eq!(
        validate_canonical_descriptor(&descriptor),
        SdResult::VERSION
    );

    let mut descriptor = canonical;
    descriptor.header.version = 3;
    assert_eq!(
        validate_canonical_descriptor(&descriptor),
        SdResult::VERSION
    );

    let mut descriptor = canonical;
    descriptor.host_version = 3;
    assert_eq!(
        validate_canonical_descriptor(&descriptor),
        SdResult::VERSION
    );

    let mut descriptor = canonical;
    descriptor.base_contract_version = 2;
    assert_eq!(
        validate_canonical_descriptor(&descriptor),
        SdResult::VERSION
    );

    let mut descriptor = canonical;
    descriptor.reserved0 = 1;
    assert_eq!(
        validate_canonical_descriptor(&descriptor),
        SdResult::VERSION
    );

    let mut descriptor = canonical;
    descriptor.contract_sha256[0] ^= 0xff;
    assert_eq!(
        validate_canonical_descriptor(&descriptor),
        SdResult::VERSION
    );
}

#[test]
fn header_exactness_is_size_and_version() {
    let header = SdHeader::for_type::<SdModuleDescriptorV2>();
    assert_eq!(header.size, 56);
    assert_eq!(header.version, SD_ABI_MAJOR);
    assert!(header.is_exact::<SdModuleDescriptorV2>());
    assert!(!header.is_exact::<SdHeader>());
}

#[test]
fn ex_descriptor_is_canonical_2_1() {
    let mut descriptor = SdModuleDescriptorV2Ex::new_for_query();
    assert_eq!(descriptor.header.size, SD_MODULE_DESCRIPTOR_V2EX_SIZE);
    assert_eq!(descriptor.header.version, 1);
    assert_eq!(descriptor.abi_major, 0);
    assert_eq!(descriptor.abi_minor, 0);
    assert_eq!(descriptor.min_host_minor, 0);
    assert_eq!(descriptor.feature_bits, 0);
    assert_eq!(descriptor.contract_sha256, [0; 32]);

    assert_eq!(fill_canonical_descriptor_ex(&mut descriptor), SdResult::OK);
    assert_eq!(descriptor.abi_major, SD_ABI_MAJOR);
    assert_eq!(descriptor.abi_minor, SD_ABI_MINOR);
    assert_eq!(descriptor.contract_sha256, SD_CONTRACT_SHA256);
    assert_eq!(validate_canonical_descriptor_ex(&descriptor), SdResult::OK);
    assert_eq!(descriptor, SdModuleDescriptorV2Ex::canonical());
}

#[test]
fn ex_descriptor_rejects_wrong_header_and_identity() {
    let mut descriptor = SdModuleDescriptorV2Ex::new_for_query();
    descriptor.header = SdHeader::new(64, 1);
    let before = descriptor;
    assert_eq!(
        fill_canonical_descriptor_ex(&mut descriptor),
        SdResult::VERSION
    );
    assert_eq!(descriptor, before);

    let canonical = SdModuleDescriptorV2Ex::canonical();
    assert_eq!(validate_canonical_descriptor_ex(&canonical), SdResult::OK);

    let mut descriptor = canonical;
    descriptor.abi_major = 3;
    assert_eq!(
        validate_canonical_descriptor_ex(&descriptor),
        SdResult::VERSION
    );

    let mut descriptor = canonical;
    descriptor.feature_bits = 1;
    assert_eq!(
        validate_canonical_descriptor_ex(&descriptor),
        SdResult::VERSION
    );
}
