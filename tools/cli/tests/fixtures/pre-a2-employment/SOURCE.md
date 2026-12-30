# Employment's configured payload from before G20-A2: where these files come from

Each file holds the payload of the `employment-interactions-configured` fact exactly as a `mineworld` binary built from
`main @ c6f63234a` wrote it at genesis on 2026-12-26 (macOS arm64). That build knows no `produce_permille`.
`produce_permille.rs` compares them with what this build seeds (`pr-g20-a2-produce-permille.md` §3.1, `ARC-386`).

| File | World | sha256 |
| --- | --- | --- |
| `commute-town.json` | `tools/cli/tests/worlds/commute-town` | `f0b7a2a4b81e108ae6e29f7665e4c415b2bb3fee42cb7876858b6c068f1dba7e` |
| `governed.json` | `variants::governed` with the `GOVERNANCE` and `EMPLOYMENT` of `produce_permille.rs` | `93ff2b4f2775e86699b89b7e29a2b562bca6f5b6b22f8ce24cfa2f0c227f2325` |

They were copied out of two whole saves of that build, which this directory replaces: a whole save goes stale with every
new version of any pack in it. These bytes depend on `employment`'s parameters and on the two worlds' `employment.yaml`
alone. No newline ends them.

If `employment` gets a new version on purpose, the comparison has done its work: delete it with the reason.
**Hand edits: none.**
