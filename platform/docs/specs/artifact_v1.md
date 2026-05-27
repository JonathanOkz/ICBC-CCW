# PAPIER2-ARTIFACT-V1

Status: Normative (Phase 1)

Version: 1

## Goal

This spec locks the "Proved" side of the formal model:

- define `x` and `pi` (formal model notation) in a non-ambiguous way
- define `verify(vk_i, x, pi)` as a deterministic procedure (`VerifyArtifact`)
- define how `vk_i` identifies the verifier relation (via `vkHash`)
- define `artifactDigest` (canonical hashing over off-chain artifacts)

In Phase 1:

- `x` is the exact `payload` bytes (see `platform/docs/specs/attestation_v1.md`).
- `pi` is the artifact directory content (a set of named blobs).
- `vk_i` is identified by `vkHash = keccak256(vkBytes)` and committed in both the artifact and the payload.

## Notation

- `H(x) := keccak256(x)`
- `U32BE(x)`: 4-byte big-endian encoding.
- `U64BE(x)`: 8-byte big-endian encoding.

## Artifact as a set of named blobs

An ArtifactV1 instance is a set of entries:

- `entries = { (name, bytes) }`

Where:

- `name` is an ASCII relative path using `/` separators (example: `descriptor.json`, `proofs/segment_0.bin`).
- names MUST be unique.
- names MUST NOT contain `..` segments.

Recommended minimal file set for Phase 1:

- `descriptor.json` (JCS-canonical JSON; see below)
- `manifest.json` (JCS-canonical JSON; see below)
- `workload.json` (JCS-canonical JSON; see `platform/docs/specs/workload_v1.md`)
- `vk.bin` (verifying key bytes for the chosen backend/circuit)
- `proofs/segment_<i>.bin` for `i in {0..m-1}`

## Canonical JSON requirement (descriptor/manifest)

For reproducibility, `descriptor.json` and `manifest.json` MUST be written as:

- UTF-8 encoded
- RFC 8785 JSON Canonicalization Scheme (JCS)
- no BOM
- no trailing whitespace/newlines (file bytes MUST equal the canonical JCS bytes)

If an implementation cannot produce JCS, it MUST NOT claim ArtifactV1 compliance.

## Descriptor schema (descriptor.json)

`descriptor.json` MUST include (at minimum) the following fields:

- `schemaVersion` (number): MUST be `1`
- `chainInstanceId` (number): `u64`
- `genesisRoot` (string): `0x` + 64 lowercase hex chars
- `local` (object):
  - `localSpec` (string): MUST be `PAPIER2-LOCAL-V1`
  - `workloadSpec` (string): MUST be `PAPIER2-WORKLOAD-V1`
  - `workloadFile` (string): MUST be `workload.json`
  - `h` (number): `u64`
  - `seedRun` (string): 32-byte hex string
  - `paramsWorkloadHash` (string): 32-byte hex string (MUST equal `keccak256(workload.json bytes)`)
- `proof` (object):
  - `artifactSpec` (string): MUST be `PAPIER2-ARTIFACT-V1`
  - `attestationSpec` (string): MUST be `PAPIER2-ATTESTATION-V1`
  - `proofBackendId` (string): example `groth16`
  - `circuitId` (number): `u64`
  - `segmentCount` (number): `u64`
  - `vkFile` (string): MUST be `vk.bin`
  - `vkHash` (string): 32-byte hex string (MUST equal `H(vk.bin bytes)`)
- `anchor` (object):
  - `chainId` (number): `u64`/`uint256` (EVM chain id)
  - `verifyingContract` (string): EVM address (lowercase hex with `0x`)
  - `verifier` (string): EVM address (lowercase hex with `0x`)

Implementations MAY add additional fields, but MUST NOT change the meaning of the above.

Recommended pinning metadata (strongly encouraged for Phase 1 reproducibility):

- `toolchain` (object):
  - `repoCommit` (string): git commit hash of the implementation used for the run
  - `driverVersion` (string): free-form version string (or binary hash)
  - `prover` (object):
    - `implementation` (string): example `arkworks-groth16`
    - `version` (string): example `0.4.0`
    - `proofEncodingId` (string): a stable identifier for how `proofs/segment_i.bin` are serialized
  - `host` (object):
    - `os` (string), `arch` (string), `cpu` (string)

The goal is to prevent accidental drift in `B_art_proofs` and ensure `VerifySegmentProof` is reproducible on the
intended stack.

JSON number constraint (normative, Phase 1):

- Any JSON number field that represents a `u64` MUST be in `[0, 2^53 - 1]` so it can be represented exactly by
  typical JSON tooling.
- If you need larger integers, bump the spec version and encode integer fields as decimal strings.

## Manifest schema (manifest.json)

`manifest.json` MUST include:

- `schemaVersion` (number): MUST be `1`
- `segmentCount` (number): MUST equal descriptor `segmentCount`
- `segments` (array) of length `segmentCount`, each with:
  - `index` (number): 0..segmentCount-1
  - `startHeight` (number): `u64`
  - `endHeight` (number): `u64` (MUST be > startHeight)
  - `startRoot` (string): 32-byte hex string
  - `endRoot` (string): 32-byte hex string
  - `proofFile` (string): `proofs/segment_<index>.bin`

Segment boundaries MUST follow the deterministic rule below.

## Deterministic segmentation rule

Given:

- total height `h` (number of transitions)
- `m = segmentCount`

Constraints:

- `h` MUST be >= 1 (because the claim uses `rho(h-1)` and `rho(h)`).
- `m` MUST satisfy `1 <= m <= h` (otherwise some segments would be empty, violating the manifest schema).

Define:

- `q = floor(h / m)`
- `r = h % m`

For segment `i in {0..m-1}`:

- `len_i = q + 1` if `i < r`, else `q`
- `startHeight_i = sum_{j<i} len_j`
- `endHeight_i = startHeight_i + len_i`

Heights are expressed on the `rho` index axis:

- segment `i` covers transitions `(startHeight_i -> endHeight_i)` and corresponds to roots
  `startRoot = rho(startHeight_i)` and `endRoot = rho(endHeight_i)`.

This implies the final segment ends at `endHeight_{m-1} == h`.

## Canonical artifactDigest

The artifact digest commits to the full artifact content deterministically.

For each entry `(name, bytes)` define:

- `nameBytes = ASCII(name)`
- `nameHash = H(nameBytes)`
- `contentHash = H(bytes)`
- `contentLen = U64BE(len(bytes))`
- `entryHash = H(0x10 || nameHash || contentHash || contentLen)`

Let entries be sorted by `nameBytes` ascending lexicographic (bytewise).

Then:

- `artifactDigest = H(0x11 || U32BE(fileCount) || entryHash_0 || ... || entryHash_{fileCount-1})`

## Artifact size metrics (for prototype reporting)

To report off-chain artifact sizes reproducibly, define:

- `B_art_total := sum_{(name,bytes) in entries} len(bytes)`
- `B_art_proofs := sum_{i=0..m-1} len(entries["proofs/segment_<i>.bin"])`

These metrics are independent of filesystem block sizes and do not rely on compression/container formats.

## VerifyArtifact (our verify predicate)

Input:

- `payload` bytes (this is `x`)
- an artifact directory `entries` (this is `pi`)

Output:

- boolean

`VerifyArtifact(payload, entries) = true` iff all checks pass:

1. Payload parses as `PayloadV1` and yields:
   - `chainInstanceId, height=h, prevRoot, nextRoot, artifactDigest, vkHash, segmentCount=m, circuitId`.
2. `descriptor.json`, `manifest.json`, `workload.json`, `vk.bin`, and all `proofs/segment_i.bin` exist and match
   their respective specs/schemas (descriptor/manifest in this document; workload in `platform/docs/specs/workload_v1.md`).
3. Descriptor fields match the payload fields (`chainInstanceId`, `h`, `segmentCount`, `circuitId`, `vkHash`).
4. Parse `workload.json` as `PAPIER2-WORKLOAD-V1` and require:
   - `keccak256(workload.json bytes) == descriptor.local.paramsWorkloadHash`
   - `workload.json bytes` are exactly the canonical RFC 8785 JCS bytes of the parsed JSON (no trailing newlines)
5. Recompute roots `rho(0..h)` using `PAPIER2-LOCAL-V1` from descriptor inputs. Require:
   - `prevRoot == rho(h-1)`
   - `nextRoot == rho(h)`
6. Recompute `artifactDigest'` from the full `entries` set (per Canonical artifactDigest). Require:
   - `artifactDigest' == payload.artifactDigest`
7. Recompute `vkHash' = H(vk.bin bytes)`. Require:
   - `vkHash' == payload.vkHash`
8. Segment integrity:
   - Manifest boundaries follow the deterministic segmentation rule.
   - `startRoot/endRoot` match the recomputed `rho` values for each segment.
9. Proof verification (backend-specific, but inputs are locked):
   - For each segment `i`, call `VerifySegmentProof(proofBackendId, vk.bin, SegmentStatementV1, proofs/segment_i.bin)`.
   - The SegmentStatementV1 bytes MUST be:
     - `0x20 || U64BE(1) || U64BE(chainInstanceId) || U64BE(i) || U64BE(startHeight_i) || U64BE(endHeight_i)`
       `|| startRoot || endRoot || payload.vkHash || U64BE(circuitId)`
   - If any segment fails, `VerifyArtifact` fails.

Note: The exact Groth16 statement encoding into field elements is a backend detail, but the statement BYTES above
are normative. Backends MUST document how those bytes become public inputs.

Important: SegmentStatementV1 MUST NOT include `payload.artifactDigest`, `payloadHash`, or any commitment that
depends on the proof bytes themselves. Otherwise the system becomes circular (the digest would depend on the proof
bytes while the proof statement depends on that digest), and ArtifactV1 would be unimplementable.

## Test vectors

Normative vectors live in `platform/docs/specs/test_vectors/artifact_v1.json`.

The included vectors lock `artifactDigest` and intermediate hashes for a toy file set.
