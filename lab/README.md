# Lab

`lab/` is the operating area for the prototype. The implementation lives in `platform/`; this directory gives you the scripts and local workspaces used to run it.

Use the root README for the full fresh-clone flow. In day-to-day work, the usual path is:

```sh
./lab/bin/setup
./lab/bin/single-run --height 10 --seed 0x...
./lab/bin/run-experiment
```

Generated setup files, run bundles, and reports are local outputs and are ignored by Git. Clean them with:

```sh
./lab/bin/clean-local-artifacts
```

The `fixtures/` directory is not local scratch space. It contains reference artifacts used by tests and reproducibility checks, so keep it versioned.
