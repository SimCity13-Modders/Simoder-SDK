/* @summary Additive ABI v2.1 negotiation for Simoder native modules.
 *
 * This header is deliberately separate from `native.h`: the v2 baseline
 * (`SD_CONTRACT_SHA256_HEX`, `SdHostApiV2`, five `SimoderModule_*V2` exports)
 * stays frozen. Modules built with this extension still export the baseline
 * `SimoderModule_QueryV2`; old hosts ignore `SimoderModule_QueryV2Ex`.
 */
#ifndef SIMODER_NATIVE_EX_H
#define SIMODER_NATIVE_EX_H
#include "native.h"

/* @summary Additive ABI minor version represented by this header. */
#define SD_ABI_MINOR 1u
/* @summary Schema version of SdModuleDescriptorV2Ex. */
#define SD_MODULE_DESCRIPTOR_V2EX_VERSION 1u
/* @summary Exact byte size of SdModuleDescriptorV2Ex on x86. */
#define SD_MODULE_DESCRIPTOR_V2EX_SIZE 56u
/* @summary No optional feature bits are defined for ABI 2.1. */
#define SD_FEATURE_NONE 0u

#pragma pack(push, 4)
/* @summary Extended module identity returned by SimoderModule_QueryV2Ex.
 *
 * `contract_sha256` remains the v2 baseline contract identity, not a new
 * contract hash. `feature_bits` is reserved and must be zero for ABI 2.1;
 * unknown bits are rejected by the host rather than guessed.
 */
typedef struct SdModuleDescriptorV2Ex {
    /* @summary Header: size 56, version 1. */
    SdHeader header;
    /* @summary Root ABI major version requested by the module (2). */
    uint32_t abi_major;
    /* @summary Additive ABI minor version implemented by the module (1). */
    uint32_t abi_minor;
    /* @summary Minimum host minor version required by the module (0). */
    uint32_t min_host_minor;
    /* @summary Reserved feature bits; must be zero in ABI 2.1. */
    uint32_t feature_bits;
    /* @summary Exact v2 baseline contract SHA-256. */
    uint8_t contract_sha256[32];
} SdModuleDescriptorV2Ex;

/* @summary Optional export: negotiate ABI v2.1 in addition to QueryV2.
 * @param host_version Root host ABI major (2).
 * @param descriptor Caller-sized output; zeroed on failure.
 * @return VERSION on a mismatch, INVALID on a null/!56-byte descriptor.
 */
typedef SdResult (SD_CALL *SdModuleQueryV2Ex)(uint32_t host_version, SdModuleDescriptorV2Ex *descriptor);
#pragma pack(pop)

/* @summary Compile-time x86 size assertion. */
typedef char check_SdModuleDescriptorV2Ex[(sizeof(SdModuleDescriptorV2Ex)==56)?1:-1];
/* @summary Compile-time offset assertion for the contract digest. */
typedef char check_SdModuleDescriptorV2Ex_sha[(offsetof(SdModuleDescriptorV2Ex,contract_sha256)==24)?1:-1];
#endif
