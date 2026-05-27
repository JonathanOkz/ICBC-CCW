// SPDX-License-Identifier: MIT
pragma solidity ^0.8.27;

import {Anchor} from "../src/Anchor.sol";
import {CheckpointConsumer} from "../src/CheckpointConsumer.sol";
import {AttestationV1} from "../src/lib/AttestationV1.sol";
import {PayloadV1} from "../src/lib/PayloadV1.sol";
import {TestBase} from "./TestBase.sol";

contract AnchorTest is TestBase {
    uint256 internal constant VERIFIER_PK =
        0x0123456789abcdef0123456789abcdef0123456789abcdef0123456789abcdef;

    Anchor internal anchor;
    CheckpointConsumer internal consumer;
    address internal verifier;

    uint64 internal constant CHAIN_INSTANCE_ID = 1;
    bytes32 internal constant VK_HASH = hex"c3e46051f155eeb4d6ebc2f8442406aefdac9aa02cde8693328d4ac3e58f3b96";
    uint64 internal constant CIRCUIT_ID = 1;
    bytes32 internal constant GENESIS_ROOT = hex"1111111111111111111111111111111111111111111111111111111111111111";

    function setUp() public {
        verifier = vm.addr(VERIFIER_PK);
        anchor = new Anchor(verifier, CHAIN_INSTANCE_ID, VK_HASH, CIRCUIT_ID, GENESIS_ROOT);
        consumer = new CheckpointConsumer(address(anchor));
    }

    function testEligibilityPolicy() public view {
        assertTrue(anchor.eligibility(10), "10 should be eligible");
        assertTrue(anchor.eligibility(50), "50 should be eligible");
        assertTrue(anchor.eligibility(100), "100 should be eligible");
        assertTrue(!anchor.eligibility(11), "11 should not be eligible");
    }

    function testMaterializeAndConsume() public {
        bytes memory payload = _payload(10, CIRCUIT_ID, VK_HASH);
        bytes memory signature = _signature(payload, 10);

        anchor.materialize(payload, signature);

        bytes memory stored = anchor.record(10);
        assertEq(stored, payload, "stored payload mismatch");
        assertTrue(consumer.isCheckpointed(10), "checkpoint should be visible");

        (uint64 cid, uint64 height, bytes32 prevRoot, bytes32 nextRoot) = consumer.observedClaim(10);
        assertEq(cid, CHAIN_INSTANCE_ID, "chain id mismatch");
        assertEq(height, uint256(10), "height mismatch");
        assertEq(prevRoot, hex"fdbde57f83eac5768aff00f95dad7cd102fc56764ad2cba4fe98e15a4dc90ac0", "prev root mismatch");
        assertEq(nextRoot, hex"54ba053358acd2e678bf9e20c1aaee74bb8162efc0e2b825d3d07c14319209a4", "next root mismatch");
    }

    function testDecodeClaim() public pure {
        bytes memory payload = _payload(10, CIRCUIT_ID, VK_HASH);
        (uint64 cid, uint64 height, bytes32 prevRoot, bytes32 nextRoot) = PayloadV1.decodeClaimMemory(payload);
        assertEq(cid, CHAIN_INSTANCE_ID, "decoded chain id mismatch");
        assertEq(height, uint256(10), "decoded height mismatch");
        assertEq(prevRoot, hex"fdbde57f83eac5768aff00f95dad7cd102fc56764ad2cba4fe98e15a4dc90ac0", "decoded prev mismatch");
        assertEq(nextRoot, hex"54ba053358acd2e678bf9e20c1aaee74bb8162efc0e2b825d3d07c14319209a4", "decoded next mismatch");
    }

    function testRevertOnInvalidSignature() public {
        bytes memory payload = _payload(10, CIRCUIT_ID, VK_HASH);
        bytes memory signature = _signature(payload, 10);
        signature[10] = bytes1(uint8(signature[10]) ^ 0x01);

        vm.expectRevert(abi.encodeWithSelector(AttestationV1.SignatureRecoveryFailed.selector));
        anchor.materialize(payload, signature);
    }

    function testRevertOnWrongVkHash() public {
        bytes memory payload = _payload(10, CIRCUIT_ID, bytes32(uint256(7)));
        bytes memory signature = _signature(payload, 10);

        vm.expectRevert(abi.encodeWithSelector(Anchor.UnexpectedVkHash.selector, bytes32(uint256(7)), VK_HASH));
        anchor.materialize(payload, signature);
    }

    function testRevertOnWrongCircuitId() public {
        bytes memory payload = _payload(10, 9, VK_HASH);
        bytes memory signature = _signature(payload, 10);

        vm.expectRevert(abi.encodeWithSelector(Anchor.UnexpectedCircuitId.selector, uint64(9), CIRCUIT_ID));
        anchor.materialize(payload, signature);
    }

    function testRevertOnWrongChainInstanceId() public {
        bytes memory payload = _payloadWithChain(2, 10, CIRCUIT_ID, VK_HASH);
        bytes memory signature = _signatureWithChain(payload, 2, 10);

        vm.expectRevert(abi.encodeWithSelector(Anchor.UnexpectedChainInstanceId.selector, uint64(2), CHAIN_INSTANCE_ID));
        anchor.materialize(payload, signature);
    }

    function testRevertOnDuplicate() public {
        bytes memory payload = _payload(10, CIRCUIT_ID, VK_HASH);
        bytes memory signature = _signature(payload, 10);

        anchor.materialize(payload, signature);

        vm.expectRevert(abi.encodeWithSelector(Anchor.DuplicateRecord.selector, uint64(10)));
        anchor.materialize(payload, signature);
    }

    function testRevertOnIneligibleHeight() public {
        bytes memory payload = _payload(11, CIRCUIT_ID, VK_HASH);
        bytes memory signature = _signature(payload, 11);

        vm.expectRevert(abi.encodeWithSelector(Anchor.HeightNotEligible.selector, uint64(11)));
        anchor.materialize(payload, signature);
    }

    function _payload(uint64 height, uint64 circuitId, bytes32 vkHash) internal pure returns (bytes memory) {
        return _payloadWithChain(CHAIN_INSTANCE_ID, height, circuitId, vkHash);
    }

    function _payloadWithChain(uint64 chainInstanceId, uint64 height, uint64 circuitId, bytes32 vkHash)
        internal
        pure
        returns (bytes memory)
    {
        return abi.encodePacked(
            uint64(1),
            chainInstanceId,
            height,
            bytes32(hex"fdbde57f83eac5768aff00f95dad7cd102fc56764ad2cba4fe98e15a4dc90ac0"),
            bytes32(hex"54ba053358acd2e678bf9e20c1aaee74bb8162efc0e2b825d3d07c14319209a4"),
            bytes32(hex"a953a8f19291cc79a77ad4f2f979d8565363aa0d4be80a68c7028e2c19c3ca46"),
            vkHash,
            uint64(4),
            circuitId
        );
    }

    function _signature(bytes memory payload, uint64 height) internal returns (bytes memory) {
        return _signatureWithChain(payload, CHAIN_INSTANCE_ID, height);
    }

    function _signatureWithChain(bytes memory payload, uint64 chainInstanceId, uint64 height)
        internal
        returns (bytes memory)
    {
        bytes32 payloadHash = keccak256(payload);
        bytes32 digest = AttestationV1.digest(chainInstanceId, height, payloadHash, block.chainid, address(anchor));
        (uint8 v, bytes32 r, bytes32 s) = vm.sign(VERIFIER_PK, digest);
        return abi.encodePacked(r, s, v);
    }
}
