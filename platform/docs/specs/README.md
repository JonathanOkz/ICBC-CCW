# Specs

These documents describe the byte-level rules that make the prototype reproducible.

They are the source of truth for local execution, proof artifacts, publication bytes, and attestation. If code changes one of those boundaries, update the matching spec and test vectors in the same change.

Start with:

- `local_v1.md` for deterministic local execution.
- `workload_v1.md` for workload input hashing.
- `artifact_v2.md` for artifact structure and verification.
- `attestation_v1.md` for signed publication payloads.

`artifact_v1.md` is kept only as historical context for an older artifact draft.
