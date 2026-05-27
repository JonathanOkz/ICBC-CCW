// SPDX-License-Identifier: MIT
pragma solidity ^0.8.27;

import {PayloadV1} from "./lib/PayloadV1.sol";

interface IAnchor {
    function eligibility(uint64 height) external view returns (bool);
    function record(uint64 height) external view returns (bytes memory);
}

contract CheckpointConsumer {
    error MissingCheckpoint(uint64 height);

    IAnchor public immutable anchor;

    constructor(address anchor_) {
        anchor = IAnchor(anchor_);
    }

    function isCheckpointed(uint64 height) external view returns (bool) {
        bytes memory payload = anchor.record(height);
        return anchor.eligibility(height) && payload.length != 0;
    }

    function observedClaim(uint64 height)
        external
        view
        returns (uint64 chainInstanceId, uint64 claimHeight, bytes32 prevRoot, bytes32 nextRoot)
    {
        bytes memory payload = anchor.record(height);
        if (payload.length == 0 || !anchor.eligibility(height)) {
            revert MissingCheckpoint(height);
        }
        return PayloadV1.decodeClaimMemory(payload);
    }
}

