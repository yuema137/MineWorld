# PR BC: a biography says with whom a tie from before the world was

## DESIGN FROZEN (operator approved 2026-12-29, item 26)

- **Approval, in the operator's words:** "全部同意" (all agreed), and on the progress page that holds this item: "方向基本都同意，但是要注意generic
  不要hardcode" (I agree with the direction of basically all of it, but mind that it is generic, do not hardcode).
- **Earlier rulings it changes:** none. `ARC-29` gets a note: a biography still names no pack's facts, and may ask the owner whom a fact concerns.

**Lifecycle:** `DESIGN FROZEN`. Nothing is implemented. #979 (`acquaintance-authored`, `ARC-400`), where this was open item OI-RI-2, is on `main`.
**Owners:** `sdk/rust` (the method), `systems/relationships` (the only answer), `tools/cli` (the only reader).

## 1. The problem

Alice's file says `knows: [{ person: bob, level: close }]`. One rule-driven day of Social Cafe with that line, printed by `mineworld biography`:

```text
before (measured)
  t25200   day 1  07:00:00  #47    acquaintance-authored    at -     with -
  t36901   day 1  10:15:01  #1007  became-acquainted        at cafe  with visitor "Vera Lindgren"
after (expected)
  t25200   day 1  07:00:00  #47    acquaintance-authored    at -     with bob "Bob Achterberg"
  t36901   day 1  10:15:01  #1007  became-acquainted        at cafe  with visitor "Vera Lindgren"
```

`with` lists the fact's subjects and participants. In `acquaintance-authored` Alice is the only one of both, on purpose: how she regards Bob is hers
to know. Bob is named in the payload only. In `--json`, `counterparts` and `counterpart_names` are empty for the same reason.

## 2. The proposal

One method on `SystemPack`, empty by default, reached through the installed set's `Capability` as `BIOGRAPHICAL` is:

```rust
/// Whom else a fact this pack owns concerns, beyond its subjects and participants. For readers of a whole save; never an audience.
fn also_concerns(fact: &EventEnvelope) -> Result<Vec<EntityId>, String> { Ok(Vec::new()) }
```

- `relationships` answers with the counterpart of `acquaintance-authored`, and with nobody for its other facts, whose envelopes already name both.
- `mineworld biography` asks only the pack that owns the fact's type, and only for facts already selected. It adds the answer to `with` and to the two
  JSON fields, after the subjects and participants, each person once.
- **Selection does not use the answer.** Bob's biography does not gain Alice's side of the tie; it has his own entry, from his own file.
- A payload that does not decode is a named error, as other damage in a save is, not an empty list.

## 3. Why the pack answers and not the biography

The biography reads envelopes and decodes no pack's payload (`ARC-29`, `ARC-31`), so that a new pack needs no biography code. If it decoded this fact
itself, the command would know one pack's types, and the next such pack would need another edit there. The owner already knows the payload.

## 4. Does something existing already say it?

| Existing | Why it is not enough |
| --- | --- |
| Participants | They are the audience of this fact: Bob would perceive how Alice regards him. |
| Subjects | They are not the audience here, but a biography selects by them: Alice's feeling would become an entry of Bob's life. It would also change recorded facts. |
| Wording references (`word_fact`) | **The closest.** The sentence for this fact already refers to Bob, and it needs no new interface. But the references are whatever one sentence for one observer mentions: rewording it would silently change this data, and most biographical facts have no wording. It also needs a world's state, which this command deliberately does not resume; an empty world would have to stand in. |
| `relate` (the `knows` edge) | It writes present state, not a statement about one fact, and the edge is removed when the tie is forgotten. |
| `teaches` (`ARC-405`) | It says what one learner remembers and also needs the world. `relationships` teaches nothing. |

## 5. Scope, compatibility and checks

**Generic.** The command knows no fact type and no field. The method is told in kinds: a fact, and the entities it concerns. The next pack with such a fact answers for
itself, without an edit here. There is no number and no text of ours. One test uses a small world of its own, with other people and another level of acquaintance, and a
stub pack whose fact names two others: both are printed, in the pack's order.


**Unchanged:** facts, audiences, saves, prompts, the kernel, and what any person or client perceives. Existing saves gain the name when printed again.

**Later readers, named and not built for:** a report that draws who knew whom from a save; `hired`, whose employer (an organization) is likewise only in
the payload and prints `with -`. Neither is a reason for a wider method now.

**Tests:** the existing CLI test of a tie from before the world (`knows.rs`) also checks that Alice's opening entry names Bob in text and JSON, and that Bob's
biography holds only his own side; every other entry of both biographies is unchanged. A damaged payload is refused by name.
**Mutants to catch:** the pack answers nobody; it answers the holder instead; selection also uses the answer; a decoding error becomes an empty list.
**Documents:** `MODULE_SPEC.md` (the pack's items, the `biography` command) and a note on `ARC-29`. Expected size: under 60 lines of production code.

## 6. The question, answered

**Q-BC-1.** May `SystemPack` get this one optional method, so that a biography can say "already knew Bob" instead of only "already knew somebody"?

- **Yes: approved.** One small public addition; existing packs need no change.
- **Use the wording's references instead.** No new interface, with the fragility described in §4.
- **Leave it.** The biography keeps `with -`; the name can be found only in the fact's payload or in the holder's own records.
