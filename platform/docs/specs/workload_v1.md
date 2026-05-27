# PAPIER2-WORKLOAD-V1

Status: Normative (Phase 1)

Version: 1

## Goal

Lock a replayable description of the "workload parameters" and a canonical commitment:

- define the JSON schema for workload parameters (`workload.json`)
- define the canonical bytes to hash
- define `paramsWorkloadHash`

This is needed so Phase 1 measurements can be interpreted with precise "what was executed" context.

## Canonical JSON bytes

`workload.json` MUST be written as:

- UTF-8 encoded
- RFC 8785 JSON Canonicalization Scheme (JCS)
- no BOM
- no trailing whitespace/newlines (file bytes MUST equal the canonical JCS bytes)

If an implementation cannot produce JCS, it MUST NOT claim WorkloadV1 compliance.

## Schema (workload.json)

`workload.json` MUST be a JSON object with the following fields:

- `schemaVersion` (number): MUST be `1`
- `workloadSpec` (string): MUST be `PAPIER2-WORKLOAD-V1`
- `workloadId` (string): non-empty identifier (recommended regex: `[a-z0-9_.-]+`)
- `params` (object): workload parameters

Parameter constraints (normative, Phase 1):

- All numbers in `params` MUST be integers in `[0, 2^53 - 1]` (no floats).
- All strings MUST be UTF-8 and SHOULD be ASCII for portability.
- Keys MUST be unique.

Implementations MAY add additional fields, but MUST NOT change the meaning of the required ones.

## paramsWorkloadHash

Define:

- `paramsWorkloadHash := keccak256(workloadBytes)`

Where:

- `workloadBytes` are the exact bytes of `workload.json` (canonical JCS bytes).

## Test vectors

Normative vectors live in `platform/docs/specs/test_vectors/workload_v1.json`.
