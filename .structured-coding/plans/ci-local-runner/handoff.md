# Handoff — ci-local-runner LR1

A continuation aid, never a design authority; the authority is
[`pr-lr1-self-hosted-runner.md`](pr-lr1-self-hosted-runner.md) (§13 is the live ledger).

- **PR:** LR1, self-hosted macOS runner. Branch `ci/lr1-self-hosted-runner`, worktree
  `/Users/yuema137/mineworld-worktrees/impl-lr1-runner`, base `origin/main @ e40c664a` plus the design branch
  (`d36eea5a`, fast-forward).
- **Scope and invariants:** the design's §1, §9, I-LR-1 to I-LR-3, §0's rulings. Everything stays hosted while
  `CI_RUNNER` is unset or `hosted`.
- **Endpoint authority:** design §13.1. No `sudo`, no repository-settings change, no runner registration, no
  live slot move: those are the operator's post-merge steps. Merge is the coordinator's.
- **Checkpoint:** C-1 to C-4 committed, PR #806 opened. The red team failed it (B1, B2, N1-N3); commit 6
  repairs all of it (design §13.5). One full CI run on the final head pending.
- **Next actions:** watch the PR's CI on the exact head; repair routine failures; report the PR, the evidence and
  the install script (`scripts/ci_runner/install`) to the coordinator.
- **Raised with the coordinator:** F-4 (preflight cannot read the approval policy, because `mwci` holds no
  token; the install and the health check do instead).
- **Operator steps after merge, in order:** `sudo scripts/ci_runner/install`; then `scripts/ci_runner/slot-cutover`
  as the operator; restart the lanes it lists; `rm /Users/Shared/mineworld-slots/PAUSE`; the pilot
  (A-LR-1 to A-LR-7) with `CI_RUNNER=local` set by the coordinator after the operator confirms.
