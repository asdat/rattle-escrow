# Patch guidelines

- Keep fixes narrow. Change only what the finding needs and keep the public `step` signature and the README protocol unless the finding is in the protocol itself.
- Every fix comes with a regression test that fails before the patch.
- Add the regression case as an assertion in `test.rs`.
- Contract changes in `.rt` files must also pass the native AnTT proof: `./native.sh` with a bootstrapped toolchain, the `native` target of `.oss-scanner/Dockerfile`, or the Native Rattle workflow.

## Commands

- Tests (offline, in the image): `./check.sh`
- Formatting: CI enforces no formatter. Match the surrounding style and do not reformat unrelated code (the existing files are not rustfmt-clean).
- Native proof: `./native.sh` with `RATTLE_HOME` pointing at a bootstrapped Rattle checkout (Linux x86-64 with AVX2, Bazel 9.3.1).
