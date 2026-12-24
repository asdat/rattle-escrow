# Threat model: Rattle Escrow

An escrow kernel (`escrow/src/lib.rt`): one buyer, one seller and one funded agreement. The buyer funds, then either the buyer releases to the seller or the seller refunds the buyer. The caller supplies the actor role; the host authenticates it. It has no I/O, storage or network code. It is a research prototype.

## In-scope code

- `escrow/src/lib.rt`: the Rattle source and its contracts. Main target.
- `check.sh` and `test.rs`: strip contracts, compile with overflow checks and run executable examples.
- `escrow/proofs/Lib.antt`, `escrow/BUILD.bazel`, `native.sh`: the native AnTT proof wiring.

## Adversarial inputs

- Every command field of `step`: `id`, `kind`, `actor`, `reference`, `amount`, any u64.
- Any u64 state reachable from the documented initial state, and arbitrary states for the rejection properties.

The host is trusted to pass back the state the kernel returned and to serialize calls. Within that model, an attacker controls every command field.

## Properties that must hold

- Conservation: `buyer + seller + held` never changes.
- Roles: only actor 1 (buyer) can fund and release; only actor 2 (seller) can refund.
- Settlement: release and refund move exactly the held amount, only for the open deal, and only once.
- Replay and atomic rejection as stated in the contracts; no overflow on any u64 input.

## Out of scope

- Authentication and authorization of callers, roles and agents. Every README makes the host responsible for this; the kernel trusts the values it is given.
- Storage, crash recovery, concurrency and serialization of transitions. The host must serialize calls and commit every returned field atomically; two workers reading stale state can break the global invariants by design.
- Bugs in the upstream Rattle compiler, AnTT, rustc or Z3. Report those upstream (https://github.com/anthropics/rattle). A bug in this repository's own checkers (`proof/*.py`, `check.sh`, `compile.sh`, `tests/mutations.py`) that lets a wrong kernel pass *is* in scope.
- The GitHub workflows that bootstrap the compiler (hours of CPU on hosted runners) and their runtime cost.
- Behaviour the README documents as a limitation, unless the code does something different from the documentation.
- Funding with ID 2^64 − 1. No fresh ID is left for release or refund, so the held amount stays locked. Hosts should assign IDs themselves and never accept a funding command at the maximum ID.

## Severity rubric

- **Critical:** An accepted command that creates or destroys funds, releases or refunds more than is held, or settles the same deal twice.
- **High:** A seller release or a buyer refund accepted (role check bypass given an authenticated actor value). A replayed ID accepted, or a rejected command that changes state. A reachable overflow or panic, or held funds that can never be settled by either party in a state reachable with fresh IDs.
- **Medium:** A valid funding or settlement rejected contrary to the README.
- **Low:** Documentation mismatches without a funds effect; gaps in `test.rs` coverage.

## Useful proof-of-concept types

- A Rust assertion added to `test.rs` with a concrete input tuple that breaks a contract or the README.
- For contract-level claims, a counterexample to a postcondition in `escrow/src/lib.rt`, ideally confirmed with the native target of `.oss-scanner/Dockerfile`.

Run the suite offline with `docker build -f .oss-scanner/Dockerfile -t oss-rattle-escrow . && docker run --rm --network none oss-rattle-escrow`.
