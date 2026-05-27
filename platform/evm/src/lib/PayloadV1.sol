// SPDX-License-Identifier: MIT
pragma solidity ^0.8.27;

library PayloadV1 {
    uint64 internal constant SCHEMA_VERSION = 1;
    uint256 internal constant PAYLOAD_LEN = 168;

    error InvalidPayloadLength(uint256 actualLength);
    error InvalidSchemaVersion(uint64 actualSchemaVersion);

    struct ParsedPayload {
        uint64 schemaVersion;
        uint64 chainInstanceId;
        uint64 height;
        bytes32 prevRoot;
        bytes32 nextRoot;
        bytes32 artifactDigest;
        bytes32 vkHash;
        uint64 segmentCount;
        uint64 circuitId;
    }

    function parse(bytes calldata payload) internal pure returns (ParsedPayload memory parsed) {
        if (payload.length != PAYLOAD_LEN) {
            revert InvalidPayloadLength(payload.length);
        }

        parsed.schemaVersion = _u64At(payload, 0);
        if (parsed.schemaVersion != SCHEMA_VERSION) {
            revert InvalidSchemaVersion(parsed.schemaVersion);
        }

        parsed.chainInstanceId = _u64At(payload, 8);
        parsed.height = _u64At(payload, 16);
        parsed.prevRoot = _bytes32At(payload, 24);
        parsed.nextRoot = _bytes32At(payload, 56);
        parsed.artifactDigest = _bytes32At(payload, 88);
        parsed.vkHash = _bytes32At(payload, 120);
        parsed.segmentCount = _u64At(payload, 152);
        parsed.circuitId = _u64At(payload, 160);
    }

    function parseMemory(bytes memory payload) internal pure returns (ParsedPayload memory parsed) {
        if (payload.length != PAYLOAD_LEN) {
            revert InvalidPayloadLength(payload.length);
        }

        parsed.schemaVersion = _u64AtMemory(payload, 0);
        if (parsed.schemaVersion != SCHEMA_VERSION) {
            revert InvalidSchemaVersion(parsed.schemaVersion);
        }

        parsed.chainInstanceId = _u64AtMemory(payload, 8);
        parsed.height = _u64AtMemory(payload, 16);
        parsed.prevRoot = _bytes32AtMemory(payload, 24);
        parsed.nextRoot = _bytes32AtMemory(payload, 56);
        parsed.artifactDigest = _bytes32AtMemory(payload, 88);
        parsed.vkHash = _bytes32AtMemory(payload, 120);
        parsed.segmentCount = _u64AtMemory(payload, 152);
        parsed.circuitId = _u64AtMemory(payload, 160);
    }

    function decodeClaim(bytes calldata payload)
        internal
        pure
        returns (uint64 chainInstanceId, uint64 height, bytes32 prevRoot, bytes32 nextRoot)
    {
        ParsedPayload memory parsed = parse(payload);
        return (parsed.chainInstanceId, parsed.height, parsed.prevRoot, parsed.nextRoot);
    }

    function decodeClaimMemory(bytes memory payload)
        internal
        pure
        returns (uint64 chainInstanceId, uint64 height, bytes32 prevRoot, bytes32 nextRoot)
    {
        ParsedPayload memory parsed = parseMemory(payload);
        return (parsed.chainInstanceId, parsed.height, parsed.prevRoot, parsed.nextRoot);
    }

    function _u64At(bytes calldata payload, uint256 offset) private pure returns (uint64 value) {
        for (uint256 i = 0; i < 8; ++i) {
            value = (value << 8) | uint64(uint8(payload[offset + i]));
        }
    }

    function _u64AtMemory(bytes memory payload, uint256 offset) private pure returns (uint64 value) {
        for (uint256 i = 0; i < 8; ++i) {
            value = (value << 8) | uint64(uint8(payload[offset + i]));
        }
    }

    function _bytes32At(bytes calldata payload, uint256 offset) private pure returns (bytes32 value) {
        assembly {
            value := calldataload(add(payload.offset, offset))
        }
    }

    function _bytes32AtMemory(bytes memory payload, uint256 offset) private pure returns (bytes32 value) {
        assembly {
            value := mload(add(add(payload, 0x20), offset))
        }
    }
}

