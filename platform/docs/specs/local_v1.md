# PAPIER2-LOCAL-V1

Status: Normative (Phase 1)

Version: 1

## Scope

This spec defines:

- the Local stability rule `S_i` (executable, deterministic)
- the witness `omega` (replayable transcript inputs)
- how to derive the commitment history `rho_i^0..rho_i^h`

Non-goal: reproduce a specific execution client. This is a minimal deterministic instantiation of the formal model.

## Types and encodings

All bytes are raw bytes (not hex strings) unless explicitly stated.

- `bytes32`: 32 bytes.
- `u64`: unsigned 64-bit integer.
- `U64BE(x)`: `x` encoded as exactly 8 bytes, big-endian.

Hash function:

- `H(x) := keccak256(x)` (32-byte output, Ethereum Keccak-256).

Concatenation:

- `a || b` is byte concatenation.

## Inputs

Chain instance (public seed, formal model notation `sigma_i`):

- `chainInstanceId` (`cid_i`): `u64`
- `genesisRoot` (`g_i`): `bytes32` (this is `rho_i^0`)

Run inputs:

- `h`: `u64` (height/prefix length)
- `seedRun`: `bytes32` (run seed; MUST fully determine any randomness)
- `paramsWorkloadHash`: `bytes32` (commitment to the workload parameters; MUST be computed as
  `keccak256(workloadBytes)` where `workloadBytes` are the canonical JCS bytes of `workload.json` per
  `PAPIER2-WORKLOAD-V1` in `platform/docs/specs/workload_v1.md`)

## Deterministic PRG

Define a deterministic per-step "randomness" function:

- `PRG(seedRun, t) := H(0x01 || seedRun || U64BE(t))` for `t >= 1`.

Output is `bytes32`.

## Step message

For each step `t in {1..h}` define:

- `stepMsg(t) := H(0x02 || U64BE(chainInstanceId) || U64BE(t) || PRG(seedRun,t) || paramsWorkloadHash)`

Output is `bytes32`.

## Root transition

Define the commitment history:

- `rho(0) := genesisRoot`
- for `t in {1..h}`:
  - `rho(t) := H(0x03 || rho(t-1) || stepMsg(t))`

All `rho(t)` are `bytes32`.

## Witness omega

LocalV1 uses a minimal witness that allows replay:

- `omegaBytes := 0x04 || U64BE(chainInstanceId) || U64BE(h) || seedRun || paramsWorkloadHash`
- `omegaHash := H(omegaBytes)`

`omegaBytes` is the formal witness object. Implementations MAY store only `omegaHash` if they also persist the
inputs needed to reconstruct `omegaBytes` exactly.

Parsing rule (normative):

- `len(omegaBytes)` MUST be exactly `1 + 8 + 8 + 32 + 32 = 81` bytes.
- Implementations MUST reject any witness with extra trailing bytes.

## Local predicate S_i

Given inputs and a candidate history `rho(0..h)` and `omegaBytes`:

`S_i(h, rho(0..h), omegaBytes) = 1` iff all conditions hold:

1. `rho(0) == genesisRoot`.
2. `omegaBytes` parses as LocalV1 witness and matches `(chainInstanceId, h, seedRun, paramsWorkloadHash)`.
3. Recomputing `rho'(t)` via the Root transition yields `rho'(t) == rho(t)` for all `t in {1..h}`.

Otherwise `S_i(...) = 0`.

## Test vectors

Normative vectors live in `platform/docs/specs/test_vectors/local_v1.json`.

Implementations MUST match the vector outputs bit-for-bit (including intermediate values when provided).
