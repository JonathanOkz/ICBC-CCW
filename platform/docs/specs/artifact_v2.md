# PAPIER2-ARTIFACT-V2

Status: Normative (Phase 1)

Version: 2

## Goal

This spec locks the "Proved" side of the formal model for the implemented Phase 1 stack:

- define `x` and `pi` (formal model notation) in a non-ambiguous way
- define `verify(vk_i, x, pi)` as a deterministic procedure (`VerifyArtifact`)
- define how `vk_i` identifies the verifier relation (via `vkHash`)
- define the segment-level relation used by the real Groth16 backend
- define `artifactDigest` (canonical hashing over off-chain artifacts)

In Phase 1:

- `x` is the exact `payload` bytes (see `platform/docs/specs/attestation_v1.md`)
- `pi` is the artifact directory content (a set of named blobs)
- `vk_i` is identified by `vkHash = keccak256(vkBytes)` and committed in both the artifact and the payload

## Notation

- `H(x) := keccak256(x)`
- `U32BE(x)`: 4-byte big-endian encoding
- `U64BE(x)`: 8-byte big-endian encoding
- `FrBE32(x)`: BN254 scalar field element obtained by big-endian reduction of a 32-byte string modulo the field order

## Artifact as a set of named blobs

An ArtifactV2 instance is a set of entries:

- `entries = { (name, bytes) }`

Where:

- `name` is an ASCII relative path using `/` separators (example: `descriptor.json`, `proofs/segment_0.bin`)
- names MUST be unique
- names MUST NOT contain `..` segments

Required minimal file set for Phase 1:

- `descriptor.json` (JCS-canonical JSON; see below)
- `manifest.json` (JCS-canonical JSON; see below)
- `workload.json` (JCS-canonical JSON; see `platform/docs/specs/workload_v1.md`)
- `vk.bin` (verifying key bytes for the chosen backend/circuit)
- `proofs/segment_<i>.bin` for `i in {0..m-1}`

## Canonical JSON requirement

For reproducibility, `descriptor.json` and `manifest.json` MUST be written as:

- UTF-8 encoded
- RFC 8785 JSON Canonicalization Scheme (JCS)
- no BOM
- no trailing whitespace/newlines

## Descriptor schema (descriptor.json)

`descriptor.json` MUST include:

- `schemaVersion` (number): MUST be `2`
- `chainInstanceId` (number): `u64`
- `genesisRoot` (string): `0x` + 64 lowercase hex chars
- `local` (object):
  - `localSpec` (string): MUST be `PAPIER2-LOCAL-V1`
  - `workloadSpec` (string): MUST be `PAPIER2-WORKLOAD-V1`
  - `workloadFile` (string): MUST be `workload.json`
  - `h` (number): `u64`
  - `seedRun` (string): 32-byte hex string
  - `paramsWorkloadHash` (string): 32-byte hex string, MUST equal `H(workload.json bytes)`
- `proof` (object):
  - `artifactSpec` (string): MUST be `PAPIER2-ARTIFACT-V2`
  - `attestationSpec` (string): MUST be `PAPIER2-ATTESTATION-V1`
  - `proofBackendId` (string): Phase 1 implementation uses `groth16`
  - `circuitId` (number): `u64`
  - `segmentCount` (number): `u64`
  - `vkFile` (string): MUST be `vk.bin`
  - `vkHash` (string): 32-byte hex string, MUST equal `H(vk.bin bytes)`
  - `proofEncodingId` (string): stable identifier of the proof serialization format
- `anchor` (object):
  - `chainId` (number): EVM chain id
  - `verifyingContract` (string): EVM address
  - `verifier` (string): EVM address
- `toolchain` (object):
  - `repoCommit` (string)
  - `driverVersion` (string)
  - `prover` (object): `implementation`, `version`, `proofEncodingId`
  - `host` (object): `os`, `arch`, `cpu`

JSON number constraint:

- Any JSON number field that represents a `u64` MUST be in `[0, 2^53 - 1]`

## Manifest schema (manifest.json)

`manifest.json` MUST include:

- `schemaVersion` (number): MUST be `2`
- `segmentCount` (number): MUST equal descriptor `segmentCount`
- `segments` (array) of length `segmentCount`, each with:
  - `index` (number): 0..segmentCount-1
  - `startHeight` (number): `u64`
  - `endHeight` (number): `u64`, MUST be `> startHeight`
  - `startRoot` (string): 32-byte hex string
  - `endRoot` (string): 32-byte hex string
  - `segmentTranscriptCommitment` (string): 32-byte hex string
  - `proofFile` (string): `proofs/segment_<index>.bin`

## Deterministic segmentation rule

Given total height `h` and `m = segmentCount`:

- `h >= 1`
- `1 <= m <= h`
- `q = floor(h / m)`
- `r = h % m`

For segment `i in {0..m-1}`:

- `len_i = q + 1` if `i < r`, else `q`
- `startHeight_i = sum_{j<i} len_j`
- `endHeight_i = startHeight_i + len_i`

Heights are expressed on the `rho` index axis:

- segment `i` covers transitions `(startHeight_i -> endHeight_i)`
- `startRoot = rho(startHeight_i)`
- `endRoot = rho(endHeight_i)`

Phase 1 workload choices `{(10,4), (50,20), (100,40)}` imply `len_i in {2,3}`.

## Canonical artifactDigest

For each entry `(name, bytes)` define:

- `nameHash = H(ASCII(name))`
- `contentHash = H(bytes)`
- `contentLen = U64BE(len(bytes))`
- `entryHash = H(0x10 || nameHash || contentHash || contentLen)`

Entries are sorted by `name` bytewise ascending.

Then:

- `artifactDigest = H(0x11 || U32BE(fileCount) || entryHash_0 || ... || entryHash_{fileCount-1})`

## Artifact size metrics

- `B_art_total := sum_{(name,bytes) in entries} len(bytes)`
- `B_art_proofs := sum_{i=0..m-1} len(entries["proofs/segment_<i>.bin"])`

## Segment relation used by the Groth16 backend

Phase 1 uses one fixed relation with `MAX_STEPS = 3`.

For segment `i`, define the deterministic transcript from `PAPIER2-LOCAL-V1`:

- `stepCount = endHeight_i - startHeight_i`
- `stepPrevRoot_j = rho(startHeight_i + j)`
- `stepMsg_j = stepMsg(startHeight_i + j + 1)`
- `stepNextRoot_j = rho(startHeight_i + j + 1)`

for `j in {0..stepCount-1}`.

Padding rule:

- if `stepCount = 2`, the third triplet `(stepPrevRoot_2, stepMsg_2, stepNextRoot_2)` MUST be all-zero bytes32
- if `stepCount = 3`, all three triplets are populated

The backend-specific transcript commitment is defined as:

- Poseidon over BN254 with:
  - `rate = 2`
  - `capacity = 1`
  - `fullRounds = 8`
  - `partialRounds = 29`
  - `alpha = 17`
  - `ark,mds = GrainLFSR(primeBits=254, stateWidth=3, fullRounds=8, partialRounds=29, skipMatrices=0)`
- absorb order:
  1. `Fr(chainInstanceId)`
  2. `Fr(segmentIndex)`
  3. `Fr(startHeight)`
  4. `Fr(endHeight)`
  5. `Fr(stepCount)`
  6. `FrBE32(startRoot)`
  7. `FrBE32(endRoot)`
  8. `FrBE32(stepPrevRoot_0)`
  9. `FrBE32(stepMsg_0)`
  10. `FrBE32(stepNextRoot_0)`
  11. `FrBE32(stepPrevRoot_1)`
  12. `FrBE32(stepMsg_1)`
  13. `FrBE32(stepNextRoot_1)`
  14. `FrBE32(stepPrevRoot_2)`
  15. `FrBE32(stepMsg_2)`
  16. `FrBE32(stepNextRoot_2)`
  17. `FrBE32(vkHash)`
  18. `Fr(circuitId)`
- squeeze one field element and encode it back as 32 bytes big-endian; this is `segmentTranscriptCommitment`

The reduction `FrBE32` is backend-specific but normative for Phase 1. It is deterministic, though not injective over
all 32-byte strings; Phase 1 uses it as the exact circuit/native encoding boundary for the experimental stack.

## SegmentStatementV2 bytes

For each segment `i`, the normative statement bytes are:

- `0x21 || U64BE(2) || U64BE(chainInstanceId) || U64BE(i) || U64BE(startHeight_i) || U64BE(endHeight_i)`
  `|| U64BE(stepCount_i) || startRoot || endRoot || segmentTranscriptCommitment || vkHash || U64BE(circuitId)`

These bytes are the canonical, backend-independent statement encoding.

The implemented Groth16 backend maps this statement to public inputs as:

- `Fr(chainInstanceId)`
- `Fr(segmentIndex)`
- `Fr(startHeight)`
- `Fr(endHeight)`
- `Fr(stepCount)`
- `FrBE32(startRoot)`
- `FrBE32(endRoot)`
- `FrBE32(segmentTranscriptCommitment)`
- `FrBE32(vkHash)`
- `Fr(circuitId)`

## VerifyArtifact

Input:

- `payload` bytes (this is `x`)
- an artifact directory `entries` (this is `pi`)

`VerifyArtifact(payload, entries) = true` iff all checks pass:

1. Payload parses as `PayloadV1` and yields:
   - `chainInstanceId`, `height=h`, `prevRoot`, `nextRoot`, `artifactDigest`, `vkHash`, `segmentCount=m`, `circuitId`
2. `descriptor.json`, `manifest.json`, `workload.json`, `vk.bin`, and all `proofs/segment_i.bin` exist
3. Descriptor fields match the payload fields (`chainInstanceId`, `h`, `segmentCount`, `circuitId`, `vkHash`)
4. `workload.json` is canonical JCS and `H(workload.json bytes) == descriptor.local.paramsWorkloadHash`
5. Recompute roots `rho(0..h)` using `PAPIER2-LOCAL-V1`. Require:
   - `prevRoot == rho(h-1)`
   - `nextRoot == rho(h)`
6. Recompute `artifactDigest'` from the full `entries` set. Require:
   - `artifactDigest' == payload.artifactDigest`
7. Recompute `vkHash' = H(vk.bin bytes)`. Require:
   - `vkHash' == payload.vkHash`
8. Manifest integrity:
   - deterministic segmentation rule holds
   - `startRoot/endRoot` match recomputed `rho`
   - each `segmentTranscriptCommitment` matches the deterministic transcript commitment above
9. Proof verification:
   - for each segment `i`, decode `proofs/segment_i.bin` according to `proofEncodingId`
   - verify Groth16 with public inputs derived from SegmentStatementV2 as defined above
   - if any segment fails, `VerifyArtifact` fails

Important:

- SegmentStatementV2 MUST NOT include `artifactDigest`, `payloadHash`, or any value that depends on the proof bytes
- otherwise the system would be circular and unimplementable

## Test vectors

Normative vectors live in `platform/docs/specs/test_vectors/artifact_v2.json`.

The included vector locks one real deterministic `h=10` run: canonical bytes, artifact digest, transcript
commitments, and proof bytes that must verify bit-for-bit on the Phase 1 stack.
