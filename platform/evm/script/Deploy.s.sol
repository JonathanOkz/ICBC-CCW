// SPDX-License-Identifier: MIT
pragma solidity ^0.8.27;

import {Anchor} from "../src/Anchor.sol";
import {CheckpointConsumer} from "../src/CheckpointConsumer.sol";

interface VmDeploy {
    function envAddress(string calldata name) external returns (address);
    function envUint(string calldata name) external returns (uint256);
    function envBytes32(string calldata name) external returns (bytes32);
    function startBroadcast(uint256 privateKey) external;
    function stopBroadcast() external;
}

address constant HEVM_ADDRESS = address(uint160(uint256(keccak256("hevm cheat code"))));

contract DeployScript {
    VmDeploy private constant vm = VmDeploy(HEVM_ADDRESS);

    function run() external returns (Anchor anchor, CheckpointConsumer consumer) {
        uint256 deployerKey = vm.envUint("DEPLOYER_PRIVATE_KEY");
        address verifier = vm.envAddress("VERIFIER_ADDRESS");
        uint64 chainInstanceId = uint64(vm.envUint("EXPECTED_CHAIN_INSTANCE_ID"));
        bytes32 expectedVkHash = vm.envBytes32("EXPECTED_VK_HASH");
        uint64 expectedCircuitId = uint64(vm.envUint("EXPECTED_CIRCUIT_ID"));
        bytes32 genesisRoot = vm.envBytes32("GENESIS_ROOT");

        vm.startBroadcast(deployerKey);
        anchor = new Anchor(verifier, chainInstanceId, expectedVkHash, expectedCircuitId, genesisRoot);
        consumer = new CheckpointConsumer(address(anchor));
        vm.stopBroadcast();
    }
}
