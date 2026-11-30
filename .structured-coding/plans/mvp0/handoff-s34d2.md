# Handoff — S34-d2 (agents see sit points; recorded MCP sit scenario)

A continuation aid, not a design authority. The authority is
[`pr-s34d-npcs-agents-sit.md`](pr-s34d-npcs-agents-sit.md) (§§1 items 6–8, 5 SD-d-5 and SD-d-7, 6 AC-d-7 to
AC-d-10, 8 "S34-d2", 12, 13).

```text
PROJECT / PR:           MineWorld mvp0 · S34-d2 (agent view, recorded-agent scenario)
PRIMARY DESIGN DOC:     .structured-coding/plans/mvp0/pr-s34d-npcs-agents-sit.md
RELATED / BINDING DOCS: step-34-posture.md; pr-s34c3-station-sit-points.md §5.5 (dated rule, Q-S34c3-3);
                        docs/decisions/ARC-147.md; CLAUDE.md; docs/ENGINEERING_RULES.md; ENGINEERING_STANDARDS.md
BRANCH / WORKTREE:      mvp0/pr-s34d2 · /Users/yuema137/mineworld-worktrees/impl-s34d2
IMPLEMENTATION BASE:    origin/main @ 73e0f91a (#579); S34-c1 #368 and S34-c2 #553 merged (Lakeside is a posture world)
APPROVED SCOPE:         design §1 items 6–8; nothing in §1 "Out"
FROZEN INVARIANTS:      design §4 (I-S34-4: no reach, occupancy or stillness computed; I-d-1 generic; I-d-3 no new
                        tool and no new act kind; zero lines in mcp_server.py and player.py)
ENDPOINT AUTHORITY:     implementation, local validation, commits, push, PR, CI repair: authorized (design §12, freeze
                        2026-10-27; coordinator dispatch 2026-11-29). Merge: operator only
VALIDATION BUDGET:      unit tests and one bounded local real-server run; the scenario over every world in CI
                        (R-LOAD-1); no real LLM; no spend
STOP CONDITION:         PR READY FOR OPERATOR REVIEW, CI green on its exact head, reported to the coordinator
DISPATCHER:             the primary coordinator, 2026-11-29 ("Take #1 yourself: implement S34-d2")
```

## Checkpoint

See the design's §13 for evidence. Overlaps: #580 (S30-k1) edits `disclosed.py`/`view.py`, #588 (PDN) edits
`models.py`/`view.py`; this branch's edits are additive; rebase or merge after they land.
