# MVP-0 decisions log

Dated record of operator rulings, coordinator merges under the standing merge authority,
and questions batched for the next milestone. Newest entries go at the end.

This tracked file is the decisions log from 2026-11-29 evening onward. Earlier entries
(2026-10-16 to 2026-11-29 20:22 PT, written by the previous coordinators) are in the
operator-side log `~/mineworld-demos/progress/pending-decisions.md`, outside the
repository; the previous-session summary at
`/Users/yuema137/mineworld-worktrees/_planning/paseo-session-summary-20261129.md` §2
condenses them.

Merges are logged here with PR, exact head, merge commit, CI result, red-team verdict and
the mutation the coordinator planted. Frozen designs remain the authority for scope; this
log records decisions, not specifications.

## 2026-11-29 evening

- **Coordination handover.** The Paseo coordinator session (`b5dce0f`) was archived at
  20:22 PT after a usage limit; its sub-agents are gone. The Claude Code primary session
  now coordinates. Handoff: [`handoff-coordinator.md`](handoff-coordinator.md).
- **Operator ruling, all recommendations accepted** — "几个问题都按照你的推荐来就行了"
  ("follow your recommendation on every question"):
  1. **Q-LB-1, launcher online backends: option A.** The launcher's hosted mode may use
     online model backends (for example OpenAI). The key is read only from local
     configuration, a spend cap must be set first, and the launcher falls back to rule
     controllers when the online backend is unreachable. This changes the frozen launcher
     hosting rule (R1 / ARC-372); a design document is required before implementation.
  2. **FE-d (#606) Q-FEd-1..8 accepted as recommended**, including that existing Lakeside
     saves stop loading (save break accepted).
  3. **S33-h sprite pick** follows the recommendation (contact sheet in
     `~/mineworld-demos/progress/visual/s33h-lakeside-2d/`).
  4. **Q-S33h-names: Lakeside's Chinese place names go into S33-h** (#601), not a
     separate PDN follow-up.
  5. **ON-c1 (#586, Q-OC-1..9) and ON-b (#591, Q-OB-1..6, Q-OB-8..17) are frozen**
     as recommended.
- **Docs-only design merges under the operator ruling above** (2026-11-29 20:24 PT):
  #586 ON-c1 setting far fields (head `fee1d8a8`, merge `c9722650`), #591 ON-b brief
  rounds (head `ee1ee63d`, merge `ac57ffe3`), #606 FE-d eat by portion (head `642a6aeb`,
  merge `ef370b48`). Red team had reported #586 and #591 FREEZE-READY and #606's R2-1
  fix at `dec7729f`; per-head review records are in
  `/Users/yuema137/mineworld-worktrees/_reviews/`.
- **Estimate unchanged:** first playable 2026-11-30 to 12-01; MVP acceptance 2026-12-03
  to 12-04.
- **#600 = F-Nc3-1, deferred to after the MVP.** With every resident on the motivated
  controller nobody buys or eats: an offered `eat`/`buy` scores at most 200 against `stay`
  at 300 (issue #600 probe: 0 of 1536 choices). It was already deferred on 2026-10-26
  (`pr-s35-nc3-motivated-sleep.md` §9); a fix changes a frozen default weight, so it is a
  design change. Fix proposal (issue #600, smallest design revision), for a post-MVP design:
  add a `base.eat` weight (at least 300, overridable) for `eat`, `drink` and `buy` offers,
  and score those offers by the `eating` hour instead of the `shopping` hour; possibly treat
  doors to food places the same way; accept with AC-Nc3-3 ("nobody famished > 24 h", all
  motivated, both worlds).
- **Spend ledger moved into the repository.** The shared paid-API ledger is now tracked at
  [`spend-ledger.md`](spend-ledger.md) and is the authority; lanes append rows through their
  PRs or through the coordinator. `_planning/SPEND_LEDGER.md` is reduced to a pointer.
  Running total at the move: US$2.06 of US$100.00.
