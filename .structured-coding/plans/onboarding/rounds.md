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
