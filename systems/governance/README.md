# governance

A System Pack for **Provisions**: rules a world may put in force or take out by a vote.

- A world declares its provisions and schedules ballots in `configure/governance.yaml`.
- A Person in a provision's electorate is offered `vote yes` and `vote no` while a ballot is open; a
  proposer is offered `propose` when no ballot is open.
- At `closes_at` the ballot closes: fewer votes than the quorum changes nothing; otherwise it passes when
  `yes × 1 000 ≥ pass_permille × (yes + no)`, and the provision is enacted or repealed.
- An author can also change a provision at a set time without a vote (`scheduled:`). People perceive that it is in
  force or no longer in force, as after a ballot; nothing announces it before.
- With `show_effects: true` on a provision, voters also read what the ballot would change, in the words of
  the pack whose rule changes ([`ARC-412`](../../docs/decisions/ARC-412.md)). Off by default.
- Votes are secret (`voted` reaches the voter only) and final. Tallies are public.

The pack never changes another System's state. A pack whose behaviour a provision changes declares the
values in its own section with `while: <provision>` and answers `provision-enacted` itself — `employment`
is the first.

```yaml
# configure/governance.yaml
provisions:
  lateness-fines:
    title: Fines for lateness
    electorate: { tag: resident }
    quorum: 3
    pass_permille: 501
    voting_minutes: 720
ballots:
  - { provision: lateness-fines, change: enact, day: 0, at: "18:00" }
scheduled:
  - { provision: lateness-fines, change: repeal, day: 14, at: "07:00" }
```

Specification: [`docs/MODULE_SPEC.md`](../../docs/MODULE_SPEC.md) §4.1 and §4.2,
[`docs/decisions/ARC-380.md`](../../docs/decisions/ARC-380.md). Source map: [`src/lib.rs`](src/lib.rs).
