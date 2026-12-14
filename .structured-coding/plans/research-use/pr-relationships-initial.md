# PR RI: authorable initial acquaintance, so housemates and spouses start out knowing each other

## DRAFT — not frozen

**Status:** a draft for review and the operator's rulings on §8. Nothing here authorizes implementation.

**Requested by:** the operator, 2026-12-13, ruling on #844's review item R2 / gap G-LT-9, relayed by the
coordinator: "the relationships pack gets an authorable initial-familiarity section, so housemates and spouses start
out knowing each other. Write it as a short separate PR design: the owner is relationships, with an ARC entry and
operator questions. Don't fold it into #844."

**Base:** `origin/main @ 8167836a2` (#829). Worktree `/Users/yuema137/mineworld-worktrees/design-rel-initial`,
branch `docs/pr-design-relationships-initial`.

**Relates to:** `ARC-28` (relationships are a `knows` edge with values this pack reduces), `ARC-31` (a section is
owned by one pack), `ARC-86` (decay and the acquaintance cap), `ARC-388` (the `home` pack, the nearest precedent for a
person section seeded at genesis), `pr-large-towns.md` D-LT-2 and gap G-LT-9, red team `_reviews/844-20261213.md`
R2.

**Owner:** `relationships` (`systems/relationships`), and nobody else (I-RI-1).

---

## 1. Problem

Step LT's D-LT-2 says a household's members are authored with "initial familiarity between housemates, through the
existing `relationships` section". The LT-c audit (`pr-large-towns.md` §15.1, C0) found that no such section
exists. Today a person comes to know another only by reduction of another pack's fact:
- `spoke`;
- `invitation-accepted`;
- `invitation-declined`;
- `group-activity-ended`.

Each of those builds `RelationshipValues::met(at, by)` from zero (`systems/relationships/src/component.rs`).

So in Larkfield a married couple and their adult children start as strangers. The red team calls this "severe for
realism and for T1", because it is the starting condition of a tie-formation study.

## 2. Audit (`origin/main @ 8167836a2`)

| Area | Finding |
| --- | --- |
| Sections | `relationships` authors nothing in a person file. Its only authored input is `configure/relationships.yaml` (the Interaction List: `rules`, `parameters`, `consequences`). |
| State | `Acquaintances` per person: `(counterpart, RelationshipValues { familiarity 0..=1000, regard -1000..=1000, exchanges, activities_shared, first_met, first_met_by, last_contact })`. |
| Edge | `knows`, directed, formed by `world.relate` in `apply` (`system.rs` ≈ l.255) together with `became-acquainted`. |
| Levels | Derived, never stored (`level.rs`): Friendly ≥ 300/100, Friend ≥ 600/300, Close ≥ 900/600. A crossing is stated as `relationship-changed`. |
| Cap | `known_at_most` (default 150) evicts the weakest tie, stating `acquaintance-forgotten`. |
| Decay | Lazy, from `last_contact` (`ARC-86`). |
| Disclosure | How Alice regards Bob is disclosed to Alice alone. |
| Precedent | `home` (`ARC-388`): a person section `home: { place }`, seeded at genesis by a section fact (`housed`, `SystemInternal`), reduced by its owner alone. |

## 3. Proposal

### 3.1 The section: `knows:` in a person file, owned by `relationships`

```yaml
# people/maria-lopez.yaml
knows:
  - { person: daniel-lopez, familiarity: 900, regard: 600 }
  - { person: ana-lopez,    familiarity: 900, regard: 600 }
```

- **Directed, like the edge.** Each file states what its own person holds about others. A spouse's file states the
  other direction, so asymmetry stays possible and nobody authors another person's mind.
- **Values:**
  - `familiarity` is 0 … 1 000. `regard` is −1 000 … 1 000 and optional, defaulting to 0.
  - `exchanges` and `activities_shared` start at 0. They count events, and none has happened in the world.
- **Refused by name at load:**
  - a key that is not a Person, or the person themself;
  - a counterpart listed twice, or a value out of bounds;
  - more entries than the person's `known_at_most`;
  - a pair the Interaction List forbids (`acquaint`, `effect: forbid`) — authoring cannot bypass the world's rule.
- **A world without `relationships`** refuses the section, as every section of a pack it does not enable (`ARC-31`).

### 3.2 Genesis

- The pack's section fact, `acquaintance-authored { person, counterpart, familiarity, regard }`, is stated at genesis.
  It is `SystemInternal`, as `housed` is, and the pack reduces it into `Acquaintances` with:
  - `first_met = last_contact = genesis`, so decay counts from the world's start;
  - `first_met_by =` that fact.
- The reduction forms the `knows` edge and states `became-acquainted`, as a first meeting does. It also states
  `relationship-changed` from `acquaintance` up to the authored level, so a biography and the client read the
  starting state the way they read any other.
- Nothing else changes. Contacts, decay, the cap and levels behave as today from that state on.

### 3.3 What the town generator (LT-d) then writes

For each household, every member gets a `knows:` entry for every other member, at values the operator rules on
(Q-RI-2). The persona still names nobody (I-LT-4). A person learns the names and faces of their household in the
world, through these entries, which are disclosed to the holder as any acquaintance is.

## 4. Decision record (proposed)

**ARC-395 (proposed) — An acquaintance may be authored at genesis by the person who holds it.** Owner
`relationships`. It amends `ARC-28`: an acquaintance is either authored by the holder's section at genesis or reduced
from another pack's fact, never anything else. The section is directed and bounded by the world's Interaction List
and by `known_at_most`. The number is provisional: the next free ARC on `main` at merge.

## 5. Invariants

- **I-RI-1.** `relationships` alone owns `Acquaintances` and `knows`. No other pack writes either.
- **I-RI-2.** A world with no `knows:` section behaves byte for byte as today. Its genesis, fingerprints and goldens
  are unchanged.
- **I-RI-3.** An authored acquaintance is indistinguishable, after genesis, from one formed by meeting at the same
  values: it decays, counts toward the cap and is disclosed the same way.
- **I-RI-4.** Authoring never bypasses the Interaction List's `acquaint` rule.

## 6. Tests and mutants (outline; detailed at freeze)

| Test | Mutant it catches |
| --- | --- |
| A two-person world with `knows:` both ways: after genesis each holds the authored values, the edges exist, and one `became-acquainted` per direction | the section parsed and not reduced |
| A one-way entry leaves the other direction empty | the reduction made symmetric |
| An entry naming a place, self, a duplicate, an out-of-bounds value or more than `known_at_most`: each refused by name at load | a check dropped |
| A pair forbidden by `acquaint`: refused at load | authoring bypasses the Interaction List |
| Decay from genesis: a value read after `familiarity_decay_days` follows the curve from `last_contact = genesis` | `last_contact` left unset or set to the epoch |
| Every bundled world: genesis and run fingerprints unchanged (I-RI-2) | an empty section emitting facts |
| Real binary: create → load → talk → persist → kill → restart → the same acquaintances | the section fact not persisted |

## 7. PR plan (outline)

- **RI-a (code):** `systems/relationships` section, the fact, the reduction and the load refusals; MODULE_SPEC
  §4.2; the generated schema; ARC-395; the tests above. Size S–M.
- **RI-b (content):** LT-d's generator writes `knows:` for households (Q-RI-2's values). That part belongs to
  Step LT, not here.

## 8. Operator questions

| ID | Question | Recommendation |
| --- | --- | --- |
| **Q-RI-1** | The section's name and shape: `knows: [{ person, familiarity, regard }]` (directed, in the holder's file), or a world-level file listing pairs? | **The person section.** One owner, one place per person, the same seam as `home`. A pair file would author two minds in one place |
| **Q-RI-2** | What values do housemates start at? Options: (a) spouses Close (900/600), adult relatives Friend (600/300), roommates Friendly (300/100); (b) a single familiarity for every housemate (e.g. 900) with regard 0, so liking emerges; (c) values from a cited survey of tie strength | **(b) familiarity 900 for every housemate, regard 0** (they know each other well; how they regard each other is what T1 measures), until a sourced figure for (a) or (c) is read. Familiarity is knowledge, which cohabitation guarantees; regard is not |
| **Q-RI-3** | Does genesis state `relationship-changed` up to the authored level, or only `became-acquainted`? | **Both.** The same facts a meeting would state, so readers need no special case |
| **Q-RI-4** | May an authored acquaintance exceed `known_at_most`, or does the cap refuse it at load? | **Refuse at load.** An authored world should not start by forgetting someone |
| **Q-RI-5** | Interim for Larkfield until RI-a merges: the persona states one's own marital status ("Married; shares a house with their spouse."), the red team's route (b)? | **No.** RI-a is small; the persona stays a summary of facts the generator already writes. T1's prereg states the starting condition either way |

## 9. Ledger

- 2026-12-13: draft written from the audit of §2; no implementation.
