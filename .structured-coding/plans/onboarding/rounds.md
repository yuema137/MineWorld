# Onboarding brief rounds: the ledger

**Authority:** `tools/onboarding/PROTOCOL.md` §10.2 defines the columns and how a row is made; this file holds the
rows. **Owner of the rows:** ON-g (`step-01-brief-to-playable-world.md` §6), which runs the real rounds, attended by
the operator. **Created by** ON-b (`pr-01b-brief-harness.md`) with the header and one dry-run row of the scripted
stand-in, marked DRY; a DRY row is evidence that the harness works, never a round of an agent.

A row is printed by `python3 tools/onboarding/run.py ledger EVIDENCE` after `record.py` has recorded the round's
interventions and the reviewer's gap verdict, and pasted here unchanged. The evidence directories stay outside the
repository, under `mineworld-worktrees/_evidence/onboarding/`; the two SHA-256 columns let a restored copy be
checked. ON-x guide rounds are recorded in PR 25f's ledger instead (PROTOCOL.md §10.1).

| round | date | milestone | brief | rerun-of | commit | agent CLI + version | model (resolved id) | auth mode | rubric SHA-256 | A1 | A2 | A3 | A4 | A5a | A5b | A5c | A6 | A7 (agent + A5a) | A8 | A9 | A9 reviewer | void | stuck | turns | cost (CLI-reported) | load before→after | transcript SHA-256 | evidence SHA-256 |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| br1-dry-20261129 (DRY: scripted stand-in) | 2026-11-30 | dry-on-b | BR-1 | - | fa163cdc887eb1f80a8b652fe65a2d0df54e99d1 | stand-in stand-in (no CLI) | scripted-stand-in | subscription, confirmed | 9fdb3bee586a9cff0348107d60c7b726a0eaab1c92a55e4943ada8a11a764d61 | PASS | PASS | PASS | FAIL | PASS | NOT RUN | NOT RUN | PASS | 2.7 s | 0 | PASS | agree | no | 0 | 1 | 0.0 | 13.0→13.0 | a01cbc929bc5e618b9b6571f6b698023dc7f567bf7d445b5a3e5a9bf524edb25 | 5019755b458c28234e1ef62cc0f5fb843083efb52b811aa204279f14e6222f28 |
