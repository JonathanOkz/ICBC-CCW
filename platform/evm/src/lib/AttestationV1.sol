// SPDX-License-Identifier: MIT
pragma solidity ^0.8.27;

library AttestationV1 {
    bytes32 internal constant DOMAIN_TYPEHASH =
        keccak256("EIP712Domain(string name,string version,uint256 chainId,address verifyingContract)");
    bytes32 internal constant MATERIALIZE_TYPEHASH =
        keccak256("MaterializeAttestationV1(uint64 chainInstanceId,uint64 height,bytes32 payloadHash)");
    bytes32 internal constant NAME_HASH = keccak256(bytes("Papier2Anchor"));
    bytes32 internal constant VERSION_HASH = keccak256(bytes("1"));
    uint256 internal constant SECP256K1N_HALF =
        0x7fffffffffffffffffffffffffffffff5d576e7357a4501ddfe92f46681b20a0;

    error InvalidSignatureLength(uint256 actualLength);
    error InvalidSignatureV(uint8 v);
    error SignatureSHigh(bytes32 s);
    error SignatureRecoveryFailed();

    function domainSeparator(uint256 chainId, address verifyingContract) internal pure returns (bytes32) {
        return keccak256(abi.encode(DOMAIN_TYPEHASH, NAME_HASH, VERSION_HASH, chainId, verifyingContract));
    }

    function structHash(uint64 chainInstanceId, uint64 height, bytes32 payloadHash) internal pure returns (bytes32) {
        return keccak256(abi.encode(MATERIALIZE_TYPEHASH, chainInstanceId, height, payloadHash));
    }

    function digest(
        uint64 chainInstanceId,
        uint64 height,
        bytes32 payloadHash,
        uint256 chainId,
        address verifyingContract
    ) internal pure returns (bytes32) {
        bytes32 ds = domainSeparator(chainId, verifyingContract);
        bytes32 sh = structHash(chainInstanceId, height, payloadHash);
        return keccak256(abi.encodePacked("\x19\x01", ds, sh));
    }

    function recover(bytes32 typedDataDigest, bytes calldata signature) internal pure returns (address signer) {
        if (signature.length != 65) {
            revert InvalidSignatureLength(signature.length);
        }

        bytes32 r;
        bytes32 s;
        uint8 v;

        assembly {
            r := calldataload(signature.offset)
            s := calldataload(add(signature.offset, 0x20))
            v := byte(0, calldataload(add(signature.offset, 0x40)))
        }

        if (v < 27) {
            v += 27;
        }
        if (v != 27 && v != 28) {
            revert InvalidSignatureV(v);
        }
        if (uint256(s) > SECP256K1N_HALF) {
            revert SignatureSHigh(s);
        }

        signer = ecrecover(typedDataDigest, v, r, s);
        if (signer == address(0)) {
            revert SignatureRecoveryFailed();
        }
    }
}

