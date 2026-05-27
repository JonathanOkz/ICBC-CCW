# ICBC-CCW Prototype

ICBC-CCW is a reproducible prototype for publishing a proved checkpoint from an off-chain run to an EVM contract.

The useful mental model is:

1. Rust executes a deterministic local workload.
2. The runner generates Groth16 proofs for the checkpoint segments.
3. The runner builds a publication bundle and signs the payload.
4. Foundry/Anvil deploy the local contracts.
5. The anchor contract stores the checkpoint, and a consumer contract reads it.

The repository is meant to let another developer clone it, run the same flow locally, and inspect the generated artifacts without needing private context.

## Layout

```text
lab/                 commands, local runs, reports, and reference fixtures
platform/apps/       runner CLI used by the lab scripts
platform/crates/     Rust implementation libraries
platform/evm/        Solidity contracts and Foundry tests
platform/docs/specs/ reproducibility specs and test vectors
```

## Other README Files

- [`lab/README.md`](lab/README.md): how local runs, reports, and fixtures are organized.
- [`lab/bin/README.md`](lab/bin/README.md): quick reference for the wrapper commands.
- [`lab/setup/README.md`](lab/setup/README.md): notes on the local proving setup workspace.
- [`platform/README.md`](platform/README.md): implementation guide for Rust and Solidity work.
- [`platform/docs/specs/README.md`](platform/docs/specs/README.md): entry point for reproducibility specs.
- [`platform/docs/specs/test_vectors/README.md`](platform/docs/specs/test_vectors/README.md): how checked-in vectors keep specs executable.

## Prerequisites

Install these tools first:

- Git
- Rust and Cargo via `rustup`: <https://rustup.rs/>
- Foundry (`forge`, `cast`, `anvil`): <https://getfoundry.sh/>
- `zsh`, used by the scripts in `lab/bin/`

Check that everything is on your `PATH`:

```sh
rustc --version
cargo --version
forge --version
cast --version
anvil --version
```

The project has been validated locally with Rust/Cargo 1.88 and Foundry 1.6.0.

## Start From A Fresh Clone

Run the test suites first:

```sh
./lab/bin/rust-test
./lab/bin/evm-test
```

Create the local proving setup:

```sh
./lab/bin/setup
```

Run a short end-to-end checkpoint publication:

```sh
./lab/bin/single-run \
  --height 10 \
  --seed 0x0000000000000000000000000000000000000000000000000000000000000001 \
  --run-id smoke_public
```

The command prints a JSON summary. Timings vary by machine, but a healthy smoke run should show `segmentCount` equal to `4`, stable payload/signature/calldata sizes, and local publication gas around `198k`.

## Optional Full Campaign

After the smoke run passes, you can reproduce the full local campaign:

```sh
./lab/bin/run-experiment
```

This runs three heights with three repeats each and writes reports under `lab/reports/`. It generates real proofs, so it can take several minutes on a laptop.

To rebuild reports from existing campaign runs:

```sh
./lab/bin/report
```

## Local Outputs

Runs create local setup files, proof bundles, reports, Rust build output, and Foundry build/cache output. Those files are ignored by Git and can be deleted at any time.

Reference fixtures under `lab/fixtures/` are different: they are checked in on purpose and should stay versioned.

Clean rebuildable outputs with:

```sh
./lab/bin/clean-local-artifacts
```

## Common Commands

| Command | Purpose |
| --- | --- |
| `./lab/bin/rust-test` | run the Rust workspace tests |
| `./lab/bin/evm-test` | run the Foundry contract tests |
| `./lab/bin/setup` | create local proving setup files |
| `./lab/bin/single-run --height 10 --seed 0x...` | run one fast end-to-end check |
| `./lab/bin/run-experiment` | run the full local campaign |
| `./lab/bin/report` | rebuild reports from existing campaign runs |
| `./lab/bin/clean-local-artifacts` | remove rebuildable local outputs |

## Troubleshooting

- If `single-run` cannot start the local chain, check that `anvil` is installed and on `PATH`.
- If Foundry fails before tests run, check `forge --version` and Solidity `0.8.27` support.
- If generated files look stale after moving the repo, run `./lab/bin/clean-local-artifacts`, then rerun setup and tests.
