# Lab Commands

These scripts wrap the underlying Cargo and Foundry commands from the right working directory.

| Command | Purpose |
| --- | --- |
| `./lab/bin/rust-test` | run Rust tests |
| `./lab/bin/evm-test` | run Solidity tests |
| `./lab/bin/setup` | prepare local proving files |
| `./lab/bin/single-run --height 10 --seed 0x...` | run one end-to-end checkpoint publication |
| `./lab/bin/run-experiment` | run the full local campaign |
| `./lab/bin/report` | rebuild reports from existing campaign runs |
| `./lab/bin/clean-local-artifacts` | delete rebuildable local outputs |

Most scripts pass extra arguments through to the runner.
