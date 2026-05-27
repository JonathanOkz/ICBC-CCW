# Platform

`platform/` contains the implementation behind the lab commands.

- `apps/paper2-runner/` is the CLI that runs setup, smoke runs, campaigns, and reports.
- `crates/paper2-core/` holds the deterministic data formats and hashing rules.
- `crates/paper2-groth16/` handles proving setup, proof generation, and proof verification.
- `evm/` contains the Solidity contracts and Foundry tests.
- `docs/specs/` records the reproducibility rules and test vectors.

Use the wrapper scripts from the repository root for normal work. If you are changing implementation code directly, these commands are the useful lower-level entry points:

```sh
cargo test --manifest-path platform/Cargo.toml --workspace
cargo run --manifest-path platform/Cargo.toml -p paper2-runner -- setup
cargo run --manifest-path platform/Cargo.toml -p paper2-runner -- single-run --height 10 --seed 0x...
cargo run --manifest-path platform/Cargo.toml -p paper2-runner -- experiment --all
cargo run --manifest-path platform/Cargo.toml -p paper2-runner -- report
```

For contracts:

```sh
cd platform/evm
forge test
```

The runner starts Anvil and deploys the contracts during local experiment runs. Cargo and Foundry build outputs are ignored by Git.
