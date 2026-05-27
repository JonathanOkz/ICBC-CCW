# PAPIER2-ATTESTATION-V1

Status: Normative (Phase 1)

Version: 1

## Goal

This spec locks the "designated verifier/anchor path" hand-off in a proof-bound way:

- define the on-chain `payload` schema (`PayloadV1`)
- define `decode(payload) -> Claim_i(h)` projection (paper `decode`)
- define `payloadHash`
- define the EIP-712 typed data and signature verification requirements

This is the Phase 1 realization of the formal-model assumption "authenticated verifier-side hand-off".

## Notation

- `H(x) := keccak256(x)`
- `U64BE(x)`: 8-byte big-endian encoding.

## PayloadV1 (bytes)

`payload` is a byte string with a versioned fixed layout.

For `schemaVersion == 1`, the payload length MUST be exactly 168 bytes and fields are:

Offset / size / type / name

- 0 / 8 / `u64` / `schemaVersion` (MUST be `1`)
- 8 / 8 / `u64` / `chainInstanceId`
- 16 / 8 / `u64` / `height` (`h`)
- 24 / 32 / `bytes32` / `prevRoot` (`rho^{h-1}`)
- 56 / 32 / `bytes32` / `nextRoot` (`rho^{h}`)
- 88 / 32 / `bytes32` / `artifactDigest`
- 120 / 32 / `bytes32` / `vkHash`
- 152 / 8 / `u64` / `segmentCount` (`m`)
- 160 / 8 / `u64` / `circuitId`

All integer fields use `U64BE`.

### decodeClaim(payload) and decode(payload)

Define:

- `decodeClaim(payload) := (chainInstanceId, height, prevRoot, nextRoot)`

In formal model notation:

- `decode(payload)` projects to `Claim_i(h) = (cid_i, h, rho^{h-1}, rho^h)` by mapping:
  - `cid_i := chainInstanceId`
  - `h := height`
  - `rho^{h-1} := prevRoot`
  - `rho^{h} := nextRoot`

## payloadHash

Define:

- `payloadHash := H(payload)`

## EIP-712 typed data (AttestationV1)

Domain separation:

- `name`: `Papier2Anchor`
- `version`: `1`
- `chainId`: EVM chain id (uint256)
- `verifyingContract`: the deployed `Anchor` contract address

Primary type: `MaterializeAttestationV1`

Fields (and order) are:

- `uint64 chainInstanceId`
- `uint64 height`
- `bytes32 payloadHash`

The signer MUST be the designated verifier for this Anchor instance.

## On-chain verification requirements (Anchor.materialize)

Given `(payload, attestationSignature)`:

1. Parse `payload` as `PayloadV1`:
   - revert if unknown `schemaVersion`
   - revert if length mismatch for that version
2. Enforce `eligibility(height) == true` (policy is public).
3. Enforce chain instance binding (recommended for Phase 1):
   - `payload.chainInstanceId` MUST equal a contract constant/configured `expectedChainInstanceId`
4. Enforce uniqueness:
   - revert if `record(height)` already exists (duplicate post)
5. Verify the EIP-712 signature:
   - compute `payloadHash = H(payload)`
   - compute typed data digest for the domain + `MaterializeAttestationV1(chainInstanceId,height,payloadHash)`
   - recover `signer` and require `signer == verifier`
6. Store the record so that downstream contracts can read it:
   - `record(height) = payload`

Signature encoding:

- The signature MUST be provided as 65 bytes (`r || s || v`).
- `v` MAY be `27/28` or `0/1` (implementation should normalize).
- For determinism and to avoid malleability, implementations SHOULD enforce "low-s" signatures
  (`s <= secp256k1n/2`) and MUST reject invalid `v` values (anything outside `{0,1,27,28}`).

## Anti-replay rationale

- Cross-chain and cross-contract replay is prevented by EIP-712 domain separation (`chainId`, `verifyingContract`).
- Same-contract replay is prevented by the "duplicate height" rule.

## Test vectors

Normative vectors live in `platform/docs/specs/test_vectors/attestation_v1.json`.

They lock:

- a PayloadV1 example and its `payloadHash`
- an EIP-712 typed data instance
- the expected signer address and signature (for a public test private key)
