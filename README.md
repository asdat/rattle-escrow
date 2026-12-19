# Rattle Escrow

[All Rattle projects](https://github.com/asdat/awesome-rattle) · [Native checks](https://github.com/asdat/rattle-escrow/actions/workflows/native.yml) · [Apache 2.0](LICENSE)

One buyer, one seller and one open agreement. The [kernel](escrow/src/lib.rt) checks the role supplied by the caller and moves funds between balances and escrow. It models no external payment service.

## Follow one transaction

Pass the five state fields followed by command ID, operation, actor, agreement reference and amount to step. The final output field is acceptance (1 or 0).

| Command | Buyer | Seller | Held | Deal | Last ID | Accepted |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Initial state | 100 | 10 | 0 | 0 | 0 | — |
| 1 1 1 0 70 · buyer funds | 30 | 10 | 70 | 1 | 1 | 1 |
| 2 2 2 1 0 · seller tries to release | 30 | 10 | 70 | 1 | 1 | 0 |
| 3 2 1 1 0 · buyer releases | 30 | 80 | 0 | 0 | 3 | 1 |
| 4 3 2 1 0 · late refund | 30 | 80 | 0 | 0 | 3 | 0 |

Instead of release, the seller may refund the full held amount with operation 3. Settlement commands use amount zero. IDs must increase after each success. Rejection preserves all five state fields. Deposits reserve enough capacity for either settlement outcome.

## Check the model

Run `./check.sh` with Rust 1.92 for 16,250 funding scenarios, settlement paths and u64 boundaries. It strips annotations. For the actual AnTT contracts use [setup-rattle](https://github.com/asdat/setup-rattle), Bazelisk as bazel and `./native.sh`. See [test cases](test.rs).

The host must authenticate roles, serialize transitions and persist the entire state. No dispute resolution, timeout or recovery is modeled. Research only.
