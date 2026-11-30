# tools/onboarding/

The onboarding test: give a fresh agent only the guide and the reference (and, for a brief round, the onboarding
instructions and one user's world brief), ask it for a world, and see whether it gets there. The rules are in
[`PROTOCOL.md`](PROTOCOL.md).

A guide exercise:

```sh
uv run python tools/onboarding/run.py --instructions ON-1 --agent-command claude-allowlist --budget 5 \
    --binary target/debug/mineworld --out /tmp/onboarding-round-1
```

A brief round (the operator attends it, in their own terminal, and types a confirmation phrase; at most three per
agent CLI per milestone), then what only the operator knows, then the ledger row. Always through `uv run`: the
round's MCP seat needs the workspace's `mcp` and `mineworld-agent`.

```sh
uv run python tools/onboarding/run.py --brief BR-1 --agent-command claude-allowlist --budget 5 --milestone M \
    --auth-confirmed --binary target/debug/mineworld --out ~/mineworld-worktrees/_evidence/onboarding/br1-1
uv run python tools/onboarding/record.py ~/mineworld-worktrees/_evidence/onboarding/br1-1 \
    --interventions 0 --reviewer-gaps agree
uv run python tools/onboarding/run.py ledger ~/mineworld-worktrees/_evidence/onboarding/br1-1
```

It runs on the operator's machine only, under their own Claude Code login, never in CI. The agent may run only
`mineworld` and touch only the sandbox; every other tool call is denied before it runs. Prove that first:

```sh
uv run python tools/onboarding/escape_test.py --binary target/debug/mineworld --out /tmp/onboarding-escape
```

Its own tests need no model:

```sh
cargo build -p mineworld-cli
uv run --locked pytest tools/onboarding
```
