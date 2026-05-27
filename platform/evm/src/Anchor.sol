// SPDX-License-Identifier: MIT
pragma solidity ^0.8.27;

import {AttestationV1} from "./lib/AttestationV1.sol";
import {PayloadV1} from "./lib/PayloadV1.sol";

contract Anchor {
    using PayloadV1 for bytes;

    error HeightNotEligible(uint64 height);
    error DuplicateRecord(uint64 height);
    error UnexpectedChainInstanceId(uint64 actual, uint64 expected);
    error UnexpectedVkHash(bytes32 actual, bytes32 expected);
    error UnexpectedCircuitId(uint64 actual, uint64 expected);
    error UnexpectedHeightValue(uint64 payloadHeight, uint64 functionHeight);

    event Materialized(uint64 indexed height, bytes32 indexed payloadHash, bytes32 indexed artifactDigest);

    address public immutable verifier;
    uint64 public immutable expectedChainInstanceId;
    bytes32 public immutable expectedVkHash;
    uint64 public immutable expectedCircuitId;
    bytes32 public immutable genesisRoot;

    mapping(uint64 => bytes) private _records;

    constructor(
        address verifier_,
        uint64 expectedChainInstanceId_,
        bytes32 expectedVkHash_,
        uint64 expectedCircuitId_,
        bytes32 genesisRoot_
    ) {
        verifier = verifier_;
        expectedChainInstanceId = expectedChainInstanceId_;
        expectedVkHash = expectedVkHash_;
        expectedCircuitId = expectedCircuitId_;
        genesisRoot = genesisRoot_;
    }

    function eligibility(uint64 height) public pure returns (bool) {
        return height == 10 || height == 50 || height == 100;
    }

    function materialize(bytes calldata payload, bytes calldata signature) external {
        PayloadV1.ParsedPayload memory parsed = PayloadV1.parse(payload);

        if (!eligibility(parsed.height)) {
            revert HeightNotEligible(parsed.height);
        }
        if (_records[parsed.height].length != 0) {
            revert DuplicateRecord(parsed.height);
        }
        if (parsed.chainInstanceId != expectedChainInstanceId) {
            revert UnexpectedChainInstanceId(parsed.chainInstanceId, expectedChainInstanceId);
        }
        if (parsed.vkHash != expectedVkHash) {
            revert UnexpectedVkHash(parsed.vkHash, expectedVkHash);
        }
        if (parsed.circuitId != expectedCircuitId) {
            revert UnexpectedCircuitId(parsed.circuitId, expectedCircuitId);
        }

        bytes32 payloadHash = keccak256(payload);
        bytes32 typedDataDigest =
            AttestationV1.digest(parsed.chainInstanceId, parsed.height, payloadHash, block.chainid, address(this));
        address signer = AttestationV1.recover(typedDataDigest, signature);
        require(signer == verifier, "INVALID_VERIFIER");

        _records[parsed.height] = payload;
        emit Materialized(parsed.height, payloadHash, parsed.artifactDigest);
    }

    function record(uint64 height) external view returns (bytes memory) {
        return _records[height];
    }

    function decodeClaim(bytes calldata payload)
        external
        pure
        returns (uint64 chainInstanceId, uint64 height, bytes32 prevRoot, bytes32 nextRoot)
    {
        return PayloadV1.decodeClaim(payload);
    }
}

