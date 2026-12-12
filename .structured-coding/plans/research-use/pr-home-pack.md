# PR design — `home`: each Person's home Place

## DESIGN FROZEN

```text
Design revision:      r3 (the text frozen in this commit; §1–§16 and §17's contract)
Approved by:          the operator, 2026-12-09, relayed by the coordinator: "定稿，开始做" ("finalized, start
                      building"), on text r3, with Q1–Q10 all answered as recommended (below)
Red team:             r1 failed (B1, B2; _reviews/805-20261209.md), r2 passed with nits, r3 applied them
Implementation base:  current origin/main at each PR's session start (designed on e40c664a1)
Execution contract:   §17
Lifecycle:            FROZEN — HOME-a starts in a fresh session; HOME-b after HOME-a merges
```

**Frozen:** scope (§2–§12), the invariants I-H1 … I-H6 and §4/§5/§7/§8's rules, and the acceptance AC-H1 … AC-H6
with the mutants in §15. Progress, evidence and bounded corrections stay writable in §18. A change to an invariant,
a fact, a refusal code, a visibility, an API signature or the default-world list goes back to the operator.

**Operator rulings, 2026-12-09 (Q1–Q10, all as recommended; §16 keeps each question):**
- **Q1:** the pack is named `home`, with component `Home`.
- **Q2:** in r1, a home is disclosed only to its own Person.
- **Q3:** `housed` is `SystemInternal`.
- **Q4:** two PRs, HOME-a (the pack) then HOME-b (default worlds and baselines).
- **Q5:** the residents of Social Café, Market Town and Lakeside get homes (§12), and `visitor` lives at The Flats
  (`apartments`). `wanderer` and `bodies-yard` get none.
- **Q6:** the section takes the map form only, `home: { place: … }`.
- **Q7:** a home need not carry the `residential` tag.
- **Q8:** The Flats is one building-level home; there is no `resides-in` relation in r1.
- **Q9:** `messages` discloses only `has-postal-address`, never which home.
- **Q10:** a sender with no home posts from the posting Place (the sender's location at dispatch).

Q9 and Q10 are amendments to `pr-messages-pack.md`. The messages lane writes them there, and that document is
their authority; this design only points to them (§7, §16).

**Request.** The operator ruled on 2026-12-09, on the MSG-a start-up stop S1
(`pr-messages-pack.md` §16, local commit d37b1bafb, ruling r6 in 45b88bb89): **"先做一个小的“住所”模块"** ("first
build a small 'residence' module"). That means a separate prerequisite PR: `Home { place }` on a Person, set at
genesis from a section in the person's file. `messages` reads it as an optional dependency. `sleep` and `motivated`
may adopt it later; that adoption is out of scope here. The operator values realism (memory `realism-first`) and
generic, complete concepts with an MVP subset (memory `generic-complete-concepts`). Households and shared homes are
named explicitly.

**Effort.** `research-use` (`overall.md`). This PR is a prerequisite of the frozen messages design
(`pr-messages-pack.md`, branch `docs/messages-design`, PR #798), whose MSG-a is **waiting** for this pack to merge.

**Design branch:** `docs/home-pack-design`, worktree `/Users/yuema137/mineworld-worktrees/design-home-pack`, from
`origin/main` e40c664a1.

---

## What exists today (audited on `origin/main` e40c664a1)

- **No per-Person home exists anywhere.** A search of `systems/`, `contracts/`, `kernel/`, `worldpack/`,
  `authoring/` and `cognition/` for `home`, `residence`, `household`, `lives` and `dwelling` finds no component,
  relation, section or attribute that names a Person's home. The MSG-a audit found the same (S1).
- **`sleep`** decides where a person may sleep from a Place tag, not from the person
  (`systems/sleep/src/place.rs`). `SLEEPING_TAG = "residential"`. With no matching rule in the world's Interaction
  List, any `residential` Place is a place to sleep, for anybody.
- **`motivated`** gives a Place the role `Home` when its tags appear in the configured `roles.home` list
  (`cognition/motivated/src/considerations.rs` `role_of`). `at_home` means "standing in a Place with a home role",
  not "standing in my home". It reads tags from the observation (`context.here_tags`).
- **Schedules** carry a free-text segment label: `{ from: "18:00", place: apartments, label: home }`
  (`worlds/*/people/*.yaml`; `MODULE_SPEC.md` §4.1). The label is the world's word, and no pack interprets it.
- **`CORE_CONCEPTS.md`** names `PersonMovedHome` only as an example Event (§11). §8 says "a household is an
  Organization". §6.2 item 3 says "Hierarchy is a Relation, not a field": that a room is inside a building is a
  Relation between two Places.
- **The section seam** (`authoring/src/section.rs`, `ARC-31`, `ARC-36`) works like this:
  - A pack implements `AuthoredSection` with `SECTION`, `CARRIED_BY`, `type Authored`, `references` and `seed`.
  - `references` lists the keys a section names, each with the entity type it must be. The loader then refuses an
    undeclared key, or a key of the wrong type, before any world exists (`PackError::SectionNamesUnknownEntity`).
  - The loader also refuses:
    - a section in a kind of file that may not carry it (`SectionNotCarriedHere`);
    - a section whose owner the world does not enable (`ContentNeedsASystem`, `worldpack/src/read.rs` l. 928,
      `ARC-121` item 1);
    - in a build without the pack, any unknown top-level key, as an unknown field
      (`worldpack/src/content.rs`).
  - `seed` returns genesis facts in the owner's own vocabulary. The loader refuses any other pack's fact
    (`SectionStatedAnotherPacksFact`).
- **Closest precedents for shape:**
  - `systems/naming`: a person-file section becomes one genesis fact, reduced by its owner into one component. The
    pack has no system dependency. It implements `PerceptionProvider` through the `mineworld-presence` crate.
  - `systems/employment`: `job:` names a Place key through `references`. Its `hired` fact is
    `Entities{employee}`. `discloses` answers only when `observer == subject`. Employment also writes an
    `employed-by` relation beside its `Job` component.
- **Genesis-fact visibility precedents.** Some section-seeded facts are `SystemInternal`: naming's `place-named`,
  economy's `reference-declared` (`systems/economy/src/section.rs` l. 200) and attributes' `attributes-handed`.
  Others are `Entities{subject}`: `hired`, `funded`, `traits-stated`. A `SystemInternal` fact appears in no
  person's perceived stream (`mineworld perceived`, presence's audience rule, `ARC-43`).
- **Relation visibility.** Presence discloses only its own `present-in` edges (`systems/presence/src/observe.rs`
  `edges`). Other packs' relations reach no observation.
- **`Causation::WorldGenesis`** (`contracts/src/event.rs` l. 286) marks a loaded World Pack's initial facts. An
  owner can therefore tell a genesis fact from a later one.
- **Persons created after genesis exist.** The `attributes` newcomer path (`NewcomerAdmitted`,
  `authoring/attributes/src/newcomer.rs`; `tests/acceptance/tests/newcomers/`) admits them. They have no person
  file, and therefore no section.
- **Person retirement (death) is not on main.** H-1 (`pr-h1-malnutrition.md`, Q-HA-18) rules that no world
  installs `mortality` until every owner in it handles retirement. Once this pack exists, `home` is such an owner.
- **Default worlds** (`worlds/`):

  | World | Systems of note | Places tagged `residential` | People's routine `label: home` |
  | --- | --- | --- | --- |
  | `social-cafe` | presence … appearance, calendar, posture; **no sleep** | `apartments` ("The Flats") | 10 people → `apartments`; `visitor` (the player seat) and `wanderer` have none |
  | `market-town` | Social Café's list + market packs + generic packs incl. `sleep`, `needs` | `apartments` | the same 10 → `apartments`; `visitor`, `wanderer` none |
  | `lakeside` | … fishing, appearance, posture; **no sleep** | `cottages`, `boathouse` | alba, bruno, celia, elin, greta, ines → `cottages`; dario, finn, hugo, nils → `boathouse` |
  | `bodies-yard` | presence, movement, conversation, bodies, naming | none | none (12 people, no routines) |

  Market Town is Social Café copied byte for byte, plus configuration. AC-1 check 3 enforces that
  (`tests/acceptance/tests/ac1_composability.rs`):
  - Market Town may add only market-pack sections and allow-listed generic packs (`GENERIC_PACKS`, currently
    calendar, weather, happenings, sleep, needs, posture). Each pack joined that list through an `ARC-35` note.
  - In Market Town, a generic pack must follow the six market packs.
  - In Social Café, a generic pack may stand anywhere.
- **Long-run baselines.** `scripts/baselines.txt` holds per-world digests read by the nightly (`ARC-83`). A PR that
  changes a world's history re-records that world's section, with a reason line. Adding genesis facts changes the
  history: every later event id shifts. The PDN #588 reason line is the precedent.
- **Generic observation readers.** The LM controller's `situation.py` reads only the components it names, so an
  unknown component type is ignored. The MCP agent's `inspect` (`clients/agent/src/mineworld_agent/view.py`
  `components_of`) lists every disclosed component within a byte budget.

## 1. Reuse first: the models compared

| Model | What it gives | Verdict |
| --- | --- | --- |
| **Census "usual residence" and "household"**: UN *Principles and Recommendations for Population and Housing Censuses*; US Census Bureau ("a household includes all the persons who occupy a housing unit as their usual place of residence") | One usual residence per person. A household is the people who share a housing unit. Housing unit and building are distinct. | **Borrow the concepts.** In r1 a person has at most one home. Housemates are the people whose homes are the same Place. Household and housing unit are named in the complete concept (§2) and deferred. |
| **schema.org `Person.homeLocation`** | A person's residence, as a Place. | **Borrow the name and shape**: one Place per person. |
| **Kernel Relation** (`CORE_CONCEPTS.md` §9): an edge `Person → Place` | First-class typed edge. Private by default (presence discloses only `present-in`). | **Not in r1** (Q8). One representation is enough. The component is what the operator ruled, and what readers need (`home_of`). A `resides-in` edge becomes worth having when households (Organizations with member relations) arrive (A-2). Employment keeps both a component and an edge, but its edge links to an Organization. |
| **Household as an Organization** (`CORE_CONCEPTS.md` §8) | Members, owned places, accounts, rules. | **The complete concept, deferred** (A-2). r1 has no household entity. Housemates are derived from shared homes. |
| **Derive from the schedule label `home` or the `residential` tag** | Nothing new to author. | **Rejected**, as MSG-a S1 (c) found. The label is free text that no pack owns. The tag is not personal: it makes a Place sleepable for anybody. |
| A **`messages`-owned mailing address** (MSG-a S1 option (b)) | Scoped to post. | **Rejected by the operator's ruling** (S1 (a)). |

The reuse question, both halves:
- **Are we reinventing a wheel?** No library models in-world residence. The seam (section, fact, component,
  disclosure) is the framework's own and is reused unchanged.
- **Are we forcing a wheel where it does not fit?** No. The kernel Relation is declined only for r1, for the stated
  reason, and is planned for A-2.

## 2. The complete concept, and the r1 subset

The complete concept is defined up front. r1 implements only the rows marked r1.

| Concept | Meaning | r1 |
| --- | --- | --- |
| **Home** | A Person's usual residence: one Place. | **r1**: `Home { place }`. |
| **Housemates** | The Persons whose homes are the same Place. | **r1, derived** (`residents_of`). Nothing is stored. |
| **Without a home** | A Person with no `Home`: a visitor, a passer-by, a newcomer, someone homeless. | **r1**: the absence of the component. It is a legitimate state, not an error. |
| **Housing unit** | A dwelling inside a building, such as Flat 2B in The Flats. Modelled as its own Place, inside the building by a hierarchy Relation (`CORE_CONCEPTS.md` §6.2 item 3). It is never a text field on `Home`. | Deferred (A-3, content and the hierarchy Relation). In r1, a home is whatever Place the author names; in the default worlds that is the building (§12). |
| **Household** | An Organization whose members share a home (`CORE_CONCEPTS.md` §8). It can carry accounts, rules and rent. | Deferred (A-2). |
| **Tenure** | Owner, tenant or lodger, and the rent `economy` would move. | Deferred (A-2, with `economy`). |
| **Secondary residence** | A second home: a holiday cottage, or a workweek room. | Deferred (A-4). r1 is one home per person. |
| **Moving house** | A home changes at runtime, with a biographical fact. | **Not in r1** (§6); A-1. |
| **Retirement** | What happens to a home when its Person retires (dies). | Deferred to the retirement owner contract (A-6). |

The section is a map (`home: { place: … }`), not a bare key (Q6). A-2 and A-4 can then add fields such as
`household:` and `tenure:` without changing r1's form.

## 3. Ownership and data shape

- **The pack.** System Pack id `home` (Q1), crate `mineworld-home`, directory `systems/home/`. Its system type is
  `HomeSystem`, with `SystemIdentity::ID = "home"` and `SystemVersion` 1.
- **Owns:**
  - the component `Home` (`component_type = "home"`, `schema_version = 1`), on a Person;
  - the genesis fact `housed`;
  - the person-file section `home:`.
- **`Home`** is `{ place: PlaceId }`, serialized as `{ "place": <PlaceId> }`. It has one accessor,
  `place() -> PlaceId`. One home per Person in r1. Any number of Persons may name the same Place; those Persons are
  housemates.
- **Writes nothing else.** It writes no other pack's component, no Place component, no relation, no process and no
  action.
- **Dependencies.**
  - Declared system dependencies: **none**. A world may enable `home` with nothing else.
  - Cargo dependencies, by the `naming` precedent: `mineworld-authoring`, `mineworld-contracts`,
    `mineworld-kernel`, `mineworld-presence` (for the `PerceptionProvider` trait only; no system dependency),
    `mineworld-sdk`, `schemars`, `serde`, `serde_json`, `thiserror`; and `serde-saphyr` as a dev-dependency.
  - No new external dependency, so no `DEP-` record.
- **Reducer order.** `home` reduces only its own fact, so its position in `systems:` changes no other pack's
  reduction. Default worlds append it at the end of the list (§12).

## 4. The section and its validation

```yaml
# people/<key>.yaml
home:
  place: apartments        # required: a key in `places`. This person's home.
```

- **`SECTION = "home"`. `CARRIED_BY = [Person]`.**
- `type Authored = AuthoredHome`, decoded from `RawHome` with `#[serde(deny_unknown_fields)]`. It has one field,
  `place: EntityKey`, whose schema is `mineworld_authoring::schema::Key`.
- The doc comment on that field is what an author reads in the generated `docs/reference/sections.md` (`ARC-90`).
  It must say:
  - "This person's home: a place key. Several people may name the same place; they are housemates."
  - "Leave the section out for someone with no home here."
- `references` returns `[Reference { key: &place, entity_type: Place }]`.
- `requires` returns none.
- `seed` resolves the subject as a Person and the key as a Place through `Seeding::resolve`. It returns exactly one
  `housed { person, place }` emission (§5). It returns `Rejection::PreconditionFailed` only on paths the loader has
  already closed: a subject that is not a Person, or a key that does not resolve.

**Refusals, all before a world exists, each naming the file:**

| Authored | Refused by | Error |
| --- | --- | --- |
| `home:` in a place, item or organization file | loader | `SectionNotCarriedHere` (lists "person") |
| `home:` in a world whose `systems:` lacks `home` | loader | `ContentNeedsASystem` naming `home` |
| `home:` in a build without the pack installed | loader | unknown field, listing the legal keys |
| `place` naming an undeclared key, or a person, item or organization key | loader, via `references` | `SectionNamesUnknownEntity` (`expected: place`) |
| `place` missing; an unknown field such as `unit:`; `home: apartments` (a string where a map is required, Q6); `place` not a legal key | the section's own decode | serde's message at the line and column |
| a second `home:` key in one file | YAML reader | the duplicate-key refusal at its line (existing behaviour, not this pack's) |

There is **no rule that a home must carry `residential`** (Q7). Where people sleep is `sleep`'s vocabulary, and
`home` must not depend on it. In the default worlds, the consistency between home, tag and routine label is checked
by a content test (§12, b1). The loader does not check it.

## 5. The fact

| Fact (owner) | Payload | Visibility | Causation | When |
| --- | --- | --- | --- | --- |
| `housed` (home), `SCHEMA_VERSION` 1 | `{ person: PersonId, place: PlaceId }` | **`SystemInternal`** (Q3) | `WorldGenesis` | at genesis, one per person whose file has `home:` |

- **About and participants.** `.about(vec![person])`. The place is not a participant: it is not an actor in the
  fact.
- **Why `SystemInternal`.**
  1. Where one lives is state one already knows, not news. The person learns it from their own observation (§7).
  2. It keeps every Person's perceived stream byte-identical. LM memory, prompts and recorded cognition therefore
     do not move in a world that enables `home`.
  3. It matches the genesis precedents `place-named`, `reference-declared` and `attributes-handed`.
  A study reads `housed` from the save's log, as it reads `letter-delivered`.
- **Biography.** `BIOGRAPHICAL = []` in r1. Being housed at genesis is a starting condition, not an event in a
  life. A-1's `moved-home` will be biographical.
- **The reduction** (`react` on `housed`, the only write this pack makes) inserts `Home { place }` on the person
  only if all of the following hold:
  1. The fact's causation is `WorldGenesis`. Otherwise it is refused `housed-after-genesis`. This holds even though
     a dependent pack may state `housed` (`ARC-26`): r1 has no runtime change (§6).
  2. The person entity exists and is a Person, and the place entity exists and is a Place. Otherwise it is refused
     `not-a-person` / `not-a-place`.
  3. The person has no `Home` yet. Otherwise it is refused `already-housed`.

  Each refusal is `KernelError::FactRefusedByOwner` with `Rejection::System { code, detail }`, by the employment
  precedent (`systems/employment/src/system.rs` `refused`).

## 6. Change at runtime: none in r1

**Recommendation: a home cannot change at runtime in r1.**
- No act changes it, and no process does. Any `housed` fact not caused by genesis is refused (§5).
- `Home` is written once, at genesis, and never removed in r1.

This is the smallest honest model. It is also what every r1 consumer needs:
- `messages` can rely on a home being stable while a letter is in transit. Its reserved `no-home` return then cannot
  occur from `home`. Absence of a home is a genesis condition.

**Later amendment A-1, moving house** (a design of its own, to the operator):
- a fact `moved-home { person, from: Option<PlaceId>, to: Option<PlaceId>, because }`, biographical, visible to the
  person;
- who causes it: an act (`move-home`, `rent`), an Agreement with a household, or eviction by an `economy` rule;
- what `messages` does with letters in transit (forward, or return `no-home`);
- what `sleep` and `motivated` see change.

This PR changes nothing that would make A-1 harder. The reduction already keys on the person, and A-1 adds a second
fact type rather than reusing `housed`.

## 7. Visibility and disclosure (privacy)

- **`Home` is disclosed about a person only to that person** (`observer == subject`), by the employment precedent.
  The payload is `{ "place": <PlaceId> }`, the component as stored.
- Nobody else learns where someone lives from the observation. This includes housemates, visitors standing in the
  home, and spectators of another seat. The fact is `SystemInternal`, so the perceived stream does not reveal it
  either.
- **Co-resident disclosure is not in r1** (Q2). Disclosing a person's `home` to the people who share it would be
  realistic for a family flat. In the default worlds, though, the home is a whole building ("The Flats", 10
  residents; §12), so it would claim that every neighbour knows every neighbour's residence. It is deferred with
  households (A-2 / A-5), where a household is the right audience.
- **The place's name is not added to the disclosure.** A person perceives a Place's name only where `naming`
  discloses it: inside it, or over a doorway (`ARC-363`). A controller away from home sees its home's `PlaceId`.
  A controller or LM memory may map that id to a name it has perceived; this pack adds no second route for a name.
- **Other packs read `Home` server-side** through the read API (§8). That is world state read by Systems, not
  disclosure. What they reveal in their own facts is their own design's decision; for example, `messages`'
  `recipient-unreachable` is governed by `pr-messages-pack.md`.
- **Whether a known person has a postal address: a pointer, not an authority here.** The operator ruled Q9 on
  2026-12-09. `messages` discloses to an observer, about each person that observer knows, only the boolean
  `has-postal-address` (true exactly when `home_of` is `Some`). It never discloses which home, and a full mailbox or a
  death stays a `message-undeliverable` return.
  - The rule's authority is the messages lane's amendment to `pr-messages-pack.md`. That document governs its
    record, its audience and its tests.
  - What binds **this** pack: `home` discloses nothing about a home to anyone but its own Person, and provides
    `home_of` for `messages` to compute the boolean. HOME-a does not wait for the amendment.
  - The red-team history of this rule (B2, N-r2-1, N-r2-2) is in Revisions.
- **Wire and clients.** In a world that enables `home`, the self observation gains one record. The 2D and 3D clients
  show nothing new in r1. The MCP agent's generic `inspect` lists the record within its existing budget, because an
  outside agent is a player who knows where it lives (memory `agents-first-class-players`).

## 8. The read API other packs use

These are published from `mineworld-home` and are the only supported way to read a home. No pack decodes `housed`
with a copy of its shape (`ARC-28` item 3).

```rust
pub use component::Home;                 // Home::place(&self) -> PlaceId
pub use event::Housed;                   // person(), place(); for log readers
pub use system::HomeSystem;

/// The home of `person`, if the world records one.
pub fn home_of(world: &WorldRead<'_>, person: PersonId) -> Option<PlaceId>;

/// Every Person whose home is `place`, in ascending `PersonId` order; empty when nobody lives there.
pub fn residents_of(world: &WorldRead<'_>, place: PlaceId) -> Vec<PersonId>;
```

- **`residents_of` cost.** It scans `WorldRead::components::<Home>()`, so it is O(people with a home). With the
  research worlds' 10 to 12 people and towns of tens, that is cheaper than keeping an index in sync. An index is a
  later optimization if a measured need appears; no premature abstraction.
- **No liveness claim.** `home_of` and `residents_of` report recorded homes, nothing more. They do not say a
  resident is alive, present, awake or reachable. Person retirement is not on main; when it arrives, what happens to
  a retired Person's `Home` is A-6's design. Until then, a consumer that needs a living person checks liveness
  through that person's owner (for example `messages`' `died` return), never through `home`.
- **Absence.** A world that does not enable `home` has no `Home` rows. `home_of` is then `None` for everyone, and
  `residents_of` is empty. A consumer handles "no home" exactly as it handles a world without the pack.
- **The consumer's dependency** is the consumer's own design.
  - `messages` takes the crate as a Cargo dependency and does not declare a system dependency (its §7, "optional
    dependencies"). Its letters to someone without a home are refused or returned by its own rules.
  - `sleep` and `motivated` adopt later (A-7); they are not touched here.
- **No Python API in r1.** No Python consumer exists. A controller that later needs "am I at home" reads its own
  observation's `home` record and compares it with its location. This is the shape A-7 gives `motivated`.

## 9. Persistence, restart, replay

- The only state is `Home`, a reduction of `housed`. It is stored in the snapshot like every component and rebuilt
  identically by replaying the log.
- There is nothing time-dependent: no process, no schedule entry and no draw. A restart at any instant restores
  every `Home` from the snapshot. `mineworld replay` re-reduces the genesis facts and must equal the snapshot.
- **Composition.** Enabling `home` adds `home` (version 1) to the genesis composition. This is the same as any pack,
  so a world's composition digest moves when it enables `home`, and only then.

## 10. Removability

- **A world without `home` runs unchanged.** Every existing world on main today is such a world, and `bodies-yard`
  stays one after HOME-b (§12). Removing the pack means removing its `systems:` line and every `home:` section.
  Leaving a section behind is refused by name (`ContentNeedsASystem`), as for every pack (`ARC-121` item 1).
- With the pack absent:
  - no `housed` fact, no `home` record and no composition entry;
  - `home_of` is `None`, and `residents_of` is empty;
  - `messages` follows its own rule for "no home".
- **Byte identity.** A world that does not enable `home` is byte-identical in facts, summaries, composition digests
  and saves to the same world on the base commit. `home` touches no other pack's code. The `installed/` lines add a
  variant to the build, which must change no world that does not name it. This is AC-H6.
- **How byte identity is proven (red team B1).** It is proven against the **base build**, never by comparing a
  stripped copy with the bundled world. A stripped copy run by the head binary only compares the head with itself,
  and would pass even if installing `home` perturbed every world. The proof (a2 step "base-build parity") is:
  1. Build the head's release binary.
  2. Record all four bundled worlds with `scripts/ci_parity.py record --binary target/release/mineworld` (default
     profile: validate, 300 days in memory with seed 7, 30 days with a save).
  3. Assert that every world's `summary-300` key equals the `summary-300` that `scripts/baselines.txt` holds for that
     world at the base commit.
  4. Assert that a record made the same way by the base commit's binary equals the head's record in every key
     (`ci_parity.py diff BASE HEAD` reports no difference).
  5. Show the check is load-bearing with mutant M12 (§15).

  In HOME-a no bundled world enables `home`, so all four must be equal.

## 11. The two gates and the change-amplification check

- **Embodied 3D, without redesigning the kernel?** Yes. Home is semantic world state (a PlaceId). A 3D client can
  later mark the home's door or show "Home" in its UI from the self observation, with no rule in the client.
- **Both 2D and 3D, without duplicating logic?** Yes. Both clients read the same observation record. Nothing is
  evaluated in a client.
- **Change amplification.** The PR adds:
  - one new pack;
  - the two `installed/` lines and the root `[workspace.dependencies]` line, the registration every pack adds;
  - integration tests;
  - documentation.

  It makes no edit to `Person`, to another pack, to the kernel, to presence, to cognition or to a client. HOME-b's
  content changes are world data, plus AC-1's allow-list entry, which is the rule's own extension point (`ARC-35`
  notes).

## 12. The default worlds (HOME-b)

Audited files: each person's routine `label: home` place equals the place below, and each of those places is tagged
`residential`.

| World | `world.yaml` | Person files gaining `home: { place: … }` | No home |
| --- | --- | --- | --- |
| `worlds/social-cafe` | append `home` to `systems:` (a generic pack may stand anywhere here) | `people/{alice,bob,carol,dev,erin,felix,grace,hana,ivan,otto}.yaml` → `apartments`; **`people/visitor.yaml` → `apartments`** (Q5, ruled) | `wanderer` ("passing through") |
| `worlds/market-town` | append `home` to the generic tail after the six market packs | the same eleven files, byte-identical to Social Café's (AC-1 check 3) → `apartments` | `wanderer` |
| `worlds/lakeside` | append `home` to `systems:` | `people/{alba,bruno,celia,elin,greta,ines}.yaml` → `cottages`; `people/{dario,finn,hugo,nils}.yaml` → `boathouse` | none |
| `worlds/bodies-yard` | **unchanged** | none (no routines; a physics test yard) | all; it stays the baseline world without `home` |

- **Placement in the file.** The `home:` line goes directly after `routine:` in each person file, with a one-line
  comment citing this pack. Its place is the same as the routine's `home` segment, so the two can be read together.
- **The visitor seat (Q5; red team B2).** `visitor` (Vera Lindgren) is the reference human player's seat in Social
  Café and Market Town. With no home, the player could never receive or read a letter, because `messages` delivers to
  a home mailbox and reading needs presence there. That would make the reference player unable to use a whole
  feature.

  *Audit:* neither world has an inn, a guest house or a guest-room Place. The places are `apartments`, `cafe`,
  `park`, three station places, `store`, `street` and `workplace`. Vera's own routine already ends the day with
  `{ from: "20:00", place: apartments, label: stay }`: the world already has her staying at The Flats each night.
  `apartments` is tagged `residential`, so in Market Town she may already sleep there.

  *Recommendation:* give `visitor` `home: { place: apartments }`. She lodges at The Flats, a short let or guest room
  in the block. This needs no new Place or geometry, and it matches her authored day. The content test (b1) accepts
  her routine label `stay` for her home place; it does not demand `home`.

  `wanderer` (the second AC-15 player, "passing through") stays without a home. The two player seats then cover both
  cases: one who can receive letters and one who cannot.

  A dedicated inn or guest-room Place is a content amendment with geometry (A-3), not needed for r1. In Lakeside,
  every seat already has a home.
- **Granularity (Q8).** In Social Café and Market Town, ten people share The Flats as one Place. In r1 they are
  housemates of one building, with one front door, which matches the Place as authored. Per-flat Places inside the
  building are a content amendment (A-3). They need the hierarchy Relation and new geometry, which are out of scope.
- **Other world-like fixtures are not changed**: `tools/cli/tests/worlds/commute-town`, `docs/guide/examples/*`,
  `tools/cli/templates/new-world`, the onboarding fixtures, and the `entities/attributes-matraix` checks. A later
  content PR may add homes to them; nothing requires it.

## 13. PR plan, commits, validation and acceptance

**Two PRs (Q4).**
- **HOME-a**, the pack, tested on scratch copies of a world, changes no default world. It unblocks MSG-a as soon as
  it merges.
- **HOME-b** puts homes into the default worlds and re-records their baselines, a heavy job. It can run in parallel
  with MSG-a.

If the operator prefers one PR, HOME-b's commits follow HOME-a's in the same branch. The frozen invariants do not
change.

**Invariants (frozen at freeze):**
- **I-H1.** `home` alone writes `Home`, and only by reducing `housed`.
- **I-H2.** At most one `Home` per Person. No change after genesis: a non-genesis `housed` and a second `housed` are
  refused by name.
- **I-H3.** `Home` is disclosed only to its own Person. `housed` is `SystemInternal`.
- **I-H4.** No declared system dependency. No edit to any other pack, the kernel, presence, cognition or clients.
- **I-H5.** A world without `home` is byte-identical to the base.
- **I-H6.** In worlds that enable `home`, the history changes only by the added genesis `housed` facts and the
  composition entry. Every later fact's type and payload are unchanged; only event ids shift.
  - The comparison normalizes event ids **wherever they appear**: in the envelope, and inside payloads that cite an
    event, such as a `because`, a cause field or a `reply_to`-style reference. Both sides are mapped by the same
    shift.
  - If any behaviour diverges after normalization, that is a **stop condition**, not a re-record. The likely cause
    is randomness or ordering keyed by the fact sequence (an event id, a log position or a fact count used as a
    draw key). It goes to the coordinator with the first differing fact.

### HOME-a — the pack (branch `mvp1/pr-home-a-pack`)

#### a1 — the pack: section, fact, component, reduction, disclosure, read API, registration

1. **Goal.** The whole pack, as one reviewable unit. It is small: roughly six source files of under 150 lines each,
   on the `naming` layout.
2. **Scope.**
   - New `systems/home/{Cargo.toml, README.md, src/{lib.rs, codec.rs, component.rs, event.rs, section.rs,
     system.rs}}`. The read API lives in `system.rs` beside the `discloses` impl, as `names_in` lives in naming's
     `system.rs`.
   - Root `Cargo.toml` `[workspace.dependencies]`: `mineworld-home = { path = "systems/home" }`.
   - `systems/installed/Cargo.toml` (`mineworld-home = { workspace = true }`) and `systems/installed/src/lib.rs`
     (`Home => mineworld_home::HomeSystem,`).
   - **Non-goals:** any world file, any other pack, cognition, clients, `sleep`, `motivated`.
3. **Implementation plan.**
   - [x] `component.rs`: `Home { place: PlaceId }`, `owned_component!` (`home`, schema 1, owner `HomeSystem`).
   - [x] `event.rs`: `Housed { person, place }`, `Event` impl (`housed`, schema 1), `emission()` →
     `SystemInternal`, about the person.
   - [x] `section.rs`: `RawHome` (`deny_unknown_fields`, doc-commented `place`) → `AuthoredHome`;
     `AuthoredSection` with `SECTION`, `CARRIED_BY = [Person]`, `references`, `seed`. Include a schemars example.
   - [x] `system.rs`:
     - `HomeSystem` with `SystemIdentity`, `SystemPack` (`PACKAGE`, `BIOGRAPHICAL = []`, `owns_section!()`), and
       `System` (declaration owning `Home`, emitting and subscribing to `Housed`; `install` declares the
       component);
     - `react`: the reduction with the three refusals of §5, codes `housed-after-genesis`, `not-a-person`,
       `not-a-place`, `already-housed`;
     - `PerceptionProvider::discloses`: self only;
     - `home_of`, `residents_of`.
   - [x] `lib.rs`: module docs in the pack's table form (section / emits / owns / discloses / reads), and the
     public re-exports of §8.
   - [x] Registration lines in the root `Cargo.toml` and `systems/installed/`.
   - [x] `systems/home/tests/home.rs`, integration over a hand-built world with real `presence`, in the style of
     `systems/naming/tests/naming.rs`. It covers:
     - (i) seeding through the section contract, reduction, and `home_of` / `residents_of` for three people in two
       homes plus one without a home;
     - (ii) disclosure: the person's own observation has `home`; another person in the same Place, and a housemate
       in the home, get no `home` about them;
     - (iii) a test-only dependent system that states `housed` from an action, and a second genesis `housed` for
       the same person: both refused with the named codes. After each refusal, the test asserts that **no fact was
       recorded**: the log's length and last event id are unchanged, and no `housed` was added. It also asserts that
       the existing `Home` is unchanged, or still absent;
     - (iv) the section decoded from YAML text (`serde-saphyr`, as the loader does): `home: apartments`, a missing
       `place`, and `unit:` are each refused with their message.
4. **Validation plan.**
   - Unit and integration: `cargo test -p mineworld-home`.
   - Negative cases: items (iii) and (iv).
   - Default parity: none here; no world changes.
   - Static: `cargo fmt --check`, `cargo clippy -p mineworld-home -p mineworld-installed-systems --tests -D warnings`.
5. **Acceptance.**
   - `home_of(alice) == Some(apartments)` and `residents_of(apartments) == [alice, bob]` (ascending), and
     `home_of(carol) == None`, from facts reduced by the real kernel.
   - The observation has `home` for the observer only.
   - Each refusal carries its exact code.
6. **Failure and edge cases.**
   - A non-genesis or duplicate `housed` stops the dispatch with the owner's refusal; it never overwrites.
   - A malformed section stops load at its line.
   - Nothing is a warning.
7. **Commands and evidence.** Record the commands above with test counts and wall time, run through the slots
   (`/Users/yuema137/mineworld-worktrees/cast-slots/with-slot.sh`).
8. **Commit boundary.** The pack and its registration only.

- [x] Implementation · [x] Validation · [x] Review (logic: refusal order; that `seed` can never emit for a
  non-Person; that disclosure keys on `observer == subject`, not on a perceived-entity filter)

#### a2 — the real binary: validate, server path, restart, replay, export, removability

1. **Goal.** Prove the pack on the real path:
   world pack → loader → genesis → server → protocol client → kill → resume → replay → export.
2. **Scope.**
   - New `tools/cli/tests/home.rs` on the `tools/cli/tests/notices.rs` pattern (`headless`, `support::{Client,
     SaveDir, Server, run_command}`).
   - The fixture is a scratch copy of `worlds/social-cafe` with:
     - `home` appended to `systems:`;
     - `home: { place: apartments }` appended to `alice`, `bob` and `carol`;
     - `dev` left without a home.
   - **Non-goals:** no bundled world changes.
3. **Implementation plan.**
   - [x] `genesis_refusals_by_validate`: `mineworld validate` fails, naming each of:
     - `home:` in `places/cafe.yaml` (`SectionNotCarriedHere`);
     - `place: alice` (`SectionNamesUnknownEntity`);
     - `place: nowhere`;
     - `home:` in a copy whose `systems:` lacks `home` (`ContentNeedsASystem` naming `home`).
   - [x] `own_home_through_the_server`: a protocol client joins `alice`. Her observation's record about herself has
     `home` with her home's PlaceId: the id the loader resolved `apartments` to, read from the save's key table, not
     from `home` itself. A second client on `bob`, in the same Place as Alice, sees no `home` record about Alice.
     `dev`'s own observation has no `home`.
   - [x] `kill_and_resume`: the server dies of SIGKILL, and the same command starts it again. Alice's observation
     still has the same `home`. `mineworld replay` verifies the save.
   - [x] `housed_is_in_nobodys_export`: `mineworld perceived --json --person P` for alice, bob, carol and dev lists
     no `housed`. The save's log holds exactly three `housed`, all with `WorldGenesis` causation.
   - [x] `removal_is_refused_until_the_sections_go`: the fixture with `home` removed from `systems:` but its sections
     kept fails `validate` with `ContentNeedsASystem` naming `home`. With the sections also removed, it validates and
     runs one headless day (seed 7). This is a sanity check of the removal path only. It is **not** the byte-identity
     proof: a stripped copy run by the head binary compares the head with itself (red team B1).
   - [x] **Base-build parity (I-H5, AC-H6; red team B1)**, an evidence step, not a `cargo test`. Run through a
     heavy-job slot:
     1. Build `target/release/mineworld` at the PR head.
     2. Run `python3 scripts/ci_parity.py record --binary target/release/mineworld --out <head record>` over all four
        bundled worlds.
     3. Each world's `summary-300` must equal its `summary-300` in `scripts/baselines.txt` at the base commit.
     4. A record of the base commit's release binary (same command, own worktree) must equal the head record:
        `ci_parity.py diff <base record> <head record>` reports no difference for any world.
     5. Record the commands, both commits, platform and wall time in §18.
   - [x] **M12 proof**: the same steps with the M12 mutant build (§15) must fail, naming the perturbed world and its
     first differing summary line.
4. **Validation plan.**
   - `cargo test -p mineworld-cli --test home` through a slot.
   - The base-build parity record and its M12 counter-run, each once, in a heavy-job slot. The default profile is
     several minutes per world. This is the PR's only heavy job and is not repeated without a reason.
5. **Acceptance.**
   - All five tests pass on Linux, macOS and Windows CI.
   - Base-build parity: all four worlds equal to the base, both by `summary-300` against `baselines.txt` and by
     `ci_parity.py diff`. The M12 counter-run fails as expected.
   - The audience oracle is presence's export and the observation, never a value `home` reports about itself.
6. **Failure and edge cases.** `housed` facts are ordinary genesis facts. A kill during genesis behaves as it does for
   every section-seeded fact; this pack adds no new case, and the implementation session confirms the existing
   behaviour rather than assuming it. Nothing time-dependent exists to race.
7. **Commands and evidence.** As above. Local runs and CI runs are recorded separately.
8. **Commit boundary.** Tests only.

- [x] Implementation · [x] Validation · [x] Review (that no test reads an expected value from `home`'s own API;
  that the fixture's `dev` really has no section)

#### a3 — documentation and the decision record

1. **Goal.** The pack is documented where authors and agents look.
2. **Scope.**
   - `systems/home/README.md`: human orientation, linking to this design.
   - `systems/README.md`: one row in the pack list.
   - `docs/MODULE_SPEC.md` §4.1: the `home:` line in the person-file example, and a paragraph with the section's
     rules, refusals, fact, component and disclosure.
   - `docs/decisions/ARC-<next free>.md` and `INDEX.md`: a per-Person home pack, its data shape, the r1 subset,
     the deferred concepts A-1 … A-7, and the terminology note that the System Pack `home` and cognition's "memory
     home" are unrelated, the latter always written in full.
   - Regenerate `docs/reference/` with `mineworld reference --out docs/reference`, so `sections.md` and the schema
     gain `home`. The reference test enforces this.
3. **Implementation plan.**
   - [x] The files above.
   - [x] `cargo test -p mineworld-cli --test reference` passes. This is the reference drift check.
4. **Validation.** The reference test, plus `doc-headings` and `decision-ids` in `fast`.
5. **Acceptance.** The generated `sections.md` lists `home`, carried by `people/<key>.yaml`, read by `home`, with
   the field doc of §4.
6. **Edge cases.** The ARC id is checked free at commit time.
7. **Evidence.** Recorded in §18.
8. **Commit boundary.** Documentation only.

- [x] Implementation · [x] Validation · [x] Review (terminology against `CORE_CONCEPTS.md`; no requirement stated
  only in a README)

### HOME-b — the default worlds (branch `mvp1/pr-home-b-worlds`, after HOME-a merges)

#### b1 — homes in Social Café, Market Town and Lakeside

1. **Goal.** The research and reference worlds have homes (§12).
2. **Scope.**
   - The 32 person files (30 residents, plus `visitor` in two worlds, as Q5 ruled) and 3 `world.yaml` files of
     §12, with comment updates in their headers. Market Town's
     header continues to state that its person files are Social Café's plus market sections.
   - `tests/acceptance/tests/ac1_composability.rs`: `GENERIC_PACKS` gains `"home"`, with the doc comment's
     history, and an `ARC-35` note recording the operator's ruling on Q5.
   - `worldpack/tests/social_cafe.rs` `sections_do_not_move_the_facts_stated_before_them`: `home` and `home:`
     join the stripped packs and keys.
   - A new `worldpack/tests/homes.rs` loads each of the three real packs and asserts, for every person:
     - `home_of` equals the place of their routine's `label: home` segment, where they have one;
     - that place is tagged `residential`;
     - the people without a home are exactly the §12 list.
3. **Implementation plan.**
   - [x] Content edits.
   - [x] AC-1 allow-list and the `ARC-35` note.
   - [x] Test updates.
   - [x] New content test.
4. **Validation.**
   - `cargo test -p mineworld-worldpack`.
   - `cargo test -p mineworld-acceptance --test ac1_composability`.
   - The CI impact selection for `worlds/` changes (broad by design: `scripts/ci_impact.py` content roots).
   - **Default parity (I-H6):** a 30-day seed-7 headless run of each of the three worlds, before and after. The
     fact sequences, with event ids removed, are equal except for the added `housed` facts and the composition row.
     The printed summaries differ only by one `facts housed N` line (N = 11 in Social Café, 11 in Market Town,
     10 in Lakeside). Event ids are normalized in envelopes and payloads, as I-H6 states. Any other divergence is a stop.
   - **MCP agent audit.** The agent's `inspect` lists every disclosed component (`view.py` `components_of`), so the
     self entity of a seat in these worlds gains a `home` record. Before b1 is ready:
     - list every test under `clients/agent/tests/` that asserts an exact component list, an inspect payload or a
       byte budget for a seat's own entity in these worlds (for example `test_market_view.py`, `test_mcp_tools.py`,
       `test_play_lakeside.py`, and `golden/play_prompt.txt`);
     - check that the recorded fixtures (`fixtures/market-town-*.json`, `social-cafe-*.json`, provenance in
       `SOURCE.md`) are not compared with a live server;
     - update any such expectation deliberately, naming it in the evidence. Never loosen one.
   - The cognition pytest selection passes with **no cassette or golden re-recorded**: the perceived stream and
     prompts are unchanged.
5. **Acceptance.** Every condition above holds, with commands and counts recorded.
6. **Failure and edge cases.**
   - A test that hardcodes a genesis length or event id in these worlds is corrected to locate facts by type, as
     `every_person_is_named…` does. It is never loosened.
   - Each such test is listed in the evidence.
7. **Evidence.** In §18.
8. **Commit boundary.** World content and the tests that read it.

- [x] Implementation · [x] Validation · [x] Review (AC-1 delta still exactly "Social Café + configuration"; no
  person outside §12 gained a home) — evidence in §18 "HOME-b execution"

#### b2 — baselines re-recorded

1. **Goal.** The nightly long run (`ARC-83`) stays green.
2. **Scope.** `scripts/baselines.txt` sections `[world social-cafe]`, `[world market-town]`, `[world lakeside]`.
   Each gets a reason line:
   - "HOME-b #<n>: genesis gains N system-internal `housed` facts and `home` v1 in the composition. Every later
     event id shifts. No later fact's type or payload moved (I-H6). Each summary gains exactly one line,
     `facts housed N`."
   `bodies-yard` is unchanged.
3. **Implementation plan.**
   - [x] One long record (`scripts/ci_parity.py`, long profile, seed 7) on the merge with main, through a heavy-job
     slot.
   - [x] `ci_parity.py baseline write`.
   - [x] Verify that the `bodies-yard` keys are unchanged.
4. **Validation.** The written keys equal a second platform's record, where CI provides one (`ARC-49`). The
   reason-line claims are checked against the b1 parity comparison.
5. **Acceptance.** Only the three sections moved. Every reason claim is evidenced.
6. **Edge cases.** If main moves a world's baselines first, re-record once on the new merge; never edit a number by
   hand.
7. **Evidence.** Commit, platform and wall time of the long record (precedent: about 1 725 s for all worlds).
8. **Commit boundary.** `scripts/baselines.txt` only.

- [x] Implementation · [x] Validation (local; the second-platform comparison is the nightly's, `ARC-49`) · [x] Review
  — evidence in §18 "HOME-b execution", b2

### Acceptance (whole design)

- **AC-H1.** A person file's `home: { place }` becomes that person's `Home` at genesis. It is readable through
  `home_of` and `residents_of`, and survives kill, resume and replay (a1, a2).
- **AC-H2.** Every refusal in §4 and §5 happens, by name (a1, a2).
- **AC-H3.** `Home` reaches only its own person's observation. `housed` is in nobody's perceived export (a1, a2).
- **AC-H4.** No runtime change is possible in r1 (a1 iii).
- **AC-H5.** The default worlds of §12 carry the listed homes, consistent with routines and tags (b1).
- **AC-H6.** A world without `home` is byte-identical to the base build (a2 base-build parity, with M12 proving the check is load-bearing). The worlds with `home` change
  only as I-H6 states (b1, b2).

## 14. Test ownership (`test-ci-gate-rules.md` §26)

- **Static.**
  - The compiler owns typed ids and ownership: `owned_component!` with a foreign owner does not compile.
  - Clippy and fmt own style.
  - The serde derive owns field-level decoding. Unit tests assert only this pack's semantic messages, such as the
    map-only form and `unit:` refused, not that serde rejects a type mismatch.
- **Unit / in-crate integration (a1).** The reduction's refusals, disclosure keyed on self, and `residents_of`
  order and filtering.
- **Real lifecycle, the Gate-2 equivalent (a2, b1).** Loader refusals, the server path, SIGKILL resume, replay,
  export audience, removability byte identity, and default-world parity.
- **Real-LLM Gate.** **Not required.** No model is involved. The b1 claim that prompts are unchanged is checked
  deterministically by the existing scripted and cassette suites.
- **CI impact.**
  - HOME-a: `systems/home`, `systems/installed`, and every package depending on `installed`, which includes
    `tools/cli`, so the binary-driving areas run. There is no full-suite fallback.
  - HOME-b: `worlds/` is a content root, so the selection is broad. Never the `milestone` label.

## 15. Planted mutants (each must be caught by a named test; recorded in the PR evidence)

| # | Mutant | Caught by |
| --- | --- | --- |
| M1 | `discloses` returns `Home` for any observer who perceives the subject | a1 (ii); a2 `own_home_through_the_server` |
| M2 | `housed` emitted `Entities{person}` instead of `SystemInternal` | a2 `housed_is_in_nobodys_export` |
| M3 | `react` ignores the causation, so a runtime `housed` is accepted | a1 (iii) |
| M4 | `react` overwrites an existing `Home` instead of refusing `already-housed` | a1 (iii) |
| M5 | `references` returns nothing, so an unknown or person key reaches `seed` and is refused generically | a2 `genesis_refusals_by_validate` (expects `SectionNamesUnknownEntity`) |
| M6 | `CARRIED_BY` includes `Place` | a2 `genesis_refusals_by_validate` |
| M7 | `residents_of` includes persons of another home, or is unsorted | a1 (i) |
| M8 | `RawHome` without `deny_unknown_fields`, so `unit:` is silently ignored | a1 (iv) |
| M9 | The reduction is moved into `seed` (a write at load, not a reduction), so replay from the log loses `Home` | a2 `kill_and_resume` (replay) |
| M10 (HOME-b) | One Social Café person file's home differs from Market Town's copy | b1 `ac1_composability` check 3 |
| M11 (HOME-b) | One person's home differs from their routine's `home` segment | b1 `homes.rs` |
| M12 | A build in which installing `home` perturbs worlds that do not enable it. Planted through `home`'s own registration in `systems/installed/src/lib.rs`: `HomeSystem` is also added to an extension list that every world consults (for example an `advance` stop or a presence arrival resolver), so a world that never names `home` is still perturbed. The implementer picks the list whose consultation is unconditional and records which. No unrelated constant is touched | a2 base-build parity: `summary-300` differs from `baselines.txt` and `ci_parity.py diff` names the world |
| M13 | A refused `housed` still records a fact (the refusal is turned into an accepted no-op) | a1 (iii) log-length assertion |

## 16. Operator questions (each with a recommendation)

**Answered 2026-12-09: all ten as recommended** (rulings under DESIGN FROZEN). The questions are kept as asked. Q9
and Q10 are now amendments the messages lane writes into `pr-messages-pack.md`.

- **Q1. The pack's name.**
  - (a) `home`, with component `Home` (the ruling's words; the schedule label, `motivated`'s `Role::Home` and the
    messages design all say "home").
  - (b) `residence`, which avoids any confusion with cognition's "memory home".

  **Recommend (a)**, with the terminology note in the ARC record.
- **Q2. Who may observe a home.**
  - (a) Only the person themself.
  - (b) The person and their housemates.

  **Recommend (a) for r1.** In the default worlds a home is a 10-person building, so (b) would tell every neighbour
  every neighbour's residence. (b) returns with households (A-2).
- **Q3. The genesis fact's visibility.**
  - (a) `SystemInternal`: perceived streams, LM memory and cassettes unchanged. The person knows their home from the
    observation.
  - (b) `Entities{person}`, like `hired`.

  **Recommend (a).**
- **Q4. One PR or two.**
  - (a) HOME-a (the pack) unblocks MSG-a at once. HOME-b (default worlds and baseline re-record) follows in
    parallel.
  - (b) One PR.

  **Recommend (a).**
- **Q5. Which default worlds and people get homes, including the reference player.** **Recommend:**
  - Social Café, Market Town and Lakeside, with the 30 residents of §12.
  - **`visitor`, the reference human player, gets `home: { place: apartments }`.** She lodges at The Flats, where
    her routine already has her stay each night. Neither world has an inn or guest room (audited). Without a home,
    the player could never receive or read letters.
  - `wanderer` ("passing through") stays without a home, so the two player seats cover both cases.
  - `bodies-yard` stays without the pack.
  - `home` joins AC-1's generic allow-list by an `ARC-35` note.

  The alternative is to leave `visitor` without a home, accepting that the reference player is shut out of letters
  until a guest-room Place exists (A-3).
- **Q6. The section's form.**
  - (a) Map only: `home: { place: apartments }`. It leaves room for `household:` and `tenure:` later.
  - (b) Also the short form `home: apartments`.

  **Recommend (a).** One form, never two.
- **Q7. Must a home carry the `residential` tag?** **Recommend no.** Homes must not depend on `sleep`'s vocabulary,
  and a person may live above a shop. The default worlds' consistency is a content test.
- **Q8. Granularity and representation.**
  - (a) r1 homes are Places as authored, with The Flats as one building-level home. The model is a component only,
    with no `resides-in` relation.
  - (b) Split The Flats into per-flat Places now, or add the relation now.

  **Recommend (a).** Per-flat Places (A-3) and the relation with households (A-2) come later.
- **Q9. A messages amendment: "has a postal address" (red team B2).** MSG-b's "people I can write to: known people
  who have a home" needs a disclosure that neither design has. **Recommend:**
  - `messages` discloses, to an observer, for each person that observer knows, one boolean `has-postal-address`,
    true exactly when `home_of` is `Some`. It never reveals which home (§7).
  - The boolean is an address, not a delivery promise. A full mailbox or a death stays a `message-undeliverable`
    return.
  - Once ruled, it is recorded as a revision of the frozen `pr-messages-pack.md`, in MSG-a or MSG-b as the messages
    lane proposes. That document then becomes the authority, and §7 here only points to it.
  - `home` itself discloses nothing to others. This does not block HOME-a.
- **Q10. A messages amendment: postal locality for a sender with no home.** The frozen messages design decides
  local (1 day) or far (2–5 days) from the sender's and the recipient's homes. A sender without a home (`wanderer`,
  a newcomer) has none to measure from. The options:
  - (a) the origin is the Place the letter is posted from (the sender's location at dispatch), when the sender has
    no home;
  - (b) a sender without a home may not send (`no-return-address`);
  - (c) always treat it as far.

  **Recommend (a).** A postmark records where a letter was posted, so this is the realistic rule, and it keeps
  `wanderer` able to write. A sender without a home has no address for returns, so a `message-undeliverable` still
  reaches them as their own fact, which needs no address. This is the messages lane's change, reviewed with Q9.

  **Note for the messages lane.** (a) makes `messages` read the sender's current Place at dispatch. That is
  `presence`'s state (its `Presence` component / `present-in`), read through presence's published API, never
  decoded from a copy of its shape. The messages design must then record `presence` as a read. It already uses
  presence-priced spatial requirements, so check whether `presence` is already a declared dependency or must
  become one.

## Later amendments (not in this PR; each its own design)

- **A-1. Moving house.** `moved-home`, biographical; acts or agreements that cause it; `messages` forwarding.
- **A-2. Households and tenure.** A household Organization, a `resides-in` or `member-of` relation, owner, tenant
  or lodger, and rent through `economy`; co-resident disclosure.
- **A-3. Housing units.** Per-flat Places inside a building through the hierarchy Relation; content for The Flats.
- **A-4. Secondary residences.**
- **A-5. Newcomers housed at admission.** The newcomer path supplies a home.
- **A-6. Retirement.** `home` as a retirement-handling owner before any world installs `mortality` (H-1 Q-HA-18).
- **A-7. Adoption.**
  - `sleep` gains a rule form "own home";
  - `motivated`'s `at_home` compares the location with the observation's `home`;
  - an optional lint for a routine `label: home` that names a place other than the person's home.

## 17. Execution contract (FROZEN with r3, 2026-12-09)

This contract specializes `.claude/skills/structured-coding/prompts/implementation-working-rules.md`. That file's
body and `test-ci-gate-rules.md` are read in full by each implementation session; nothing here paraphrases them away.
Fields are given for each PR separately where they differ.

```text
PROJECT / PR:
  research-use — HOME-a "the home System Pack" (commits a1–a3), then
  research-use — HOME-b "homes in the default worlds" (commits b1–b2). Two PRs (Q4), each with its own fresh
  implementation session and its own context.

PRIMARY DESIGN DOC:
  .structured-coding/plans/research-use/pr-home-pack.md (this document, frozen at r3)

RELATED / BINDING DOCS:
  CLAUDE.md; docs/CORE_CONCEPTS.md (§6.2, §8, §9, §11); docs/MODULE_SPEC.md §4.1; docs/ENGINEERING_RULES.md;
  docs/ENGINEERING_STANDARDS.md; docs/decisions ARC-26, ARC-28, ARC-31, ARC-35, ARC-43, ARC-49, ARC-83, ARC-90,
  ARC-121, ARC-363; pr-messages-pack.md §7 and §16 (the consumer; its Q9/Q10 amendments are the messages lane's);
  systems/naming and systems/employment (patterns); tools/cli/tests/notices.rs (real-binary test pattern);
  scripts/ci_parity.py (base-build parity). No other document widens scope.

IMPLEMENTATION BASE:
  HOME-a: current origin/main at the session's start (this design was audited on e40c664a1; re-audit the touched
          seams if main has moved them).
  HOME-b: origin/main after HOME-a has merged.

BRANCHES / WORKTREES (one session each, CLAUDE.md §3.1):
  HOME-a: mvp1/pr-home-a-pack,   /Users/yuema137/mineworld-worktrees/impl-home-a
  HOME-b: mvp1/pr-home-b-worlds, /Users/yuema137/mineworld-worktrees/impl-home-b
  Never /tmp. Squash merges.

APPROVED SCOPE:
  HOME-a: §13 a1 (the pack and its registration), a2 (real-binary tests and the base-build parity evidence with
          M12), a3 (README, systems/README.md row, MODULE_SPEC §4.1, the ARC record, regenerated docs/reference).
  HOME-b: §13 b1 (the §12 world content as ruled in Q5, including visitor; AC-1 GENERIC_PACKS and its ARC-35 note;
          worldpack/tests/social_cafe.rs strip list; worldpack/tests/homes.rs; the MCP agent audit) and b2
          (scripts/baselines.txt for social-cafe, market-town, lakeside).
  Nothing else: no edit to sleep, motivated, messages, presence, the kernel, cognition or any client.

FROZEN INVARIANTS:
  - I-H1 … I-H6 (§13), including I-H6's id normalization and its stop on residual divergence.
  - §4: the section's form (map only), CARRIED_BY = [Person], references, and every refusal in its table.
  - §5: the fact `housed { person, place }`, SystemInternal, WorldGenesis only, BIOGRAPHICAL = [], and the
    refusal codes housed-after-genesis, not-a-person, not-a-place, already-housed.
  - §7: Home disclosed only to its own Person; no disclosure of any home to anyone else by this pack.
  - §8: the published API (Home, Housed, HomeSystem, home_of, residents_of) and its no-liveness statement.
  - §12 / Q5: exactly the listed people have homes; wanderer and bodies-yard have none.
  - Forbidden: a declared system dependency; a relation; a Python API; a runtime change of a home; a `residential`
    requirement.

APPROVED IMPLEMENTATION SEQUENCE:
  HOME-a: a1 → a2 → a3, each commit with implementation, deterministic validation and LLM logic review tracked
          separately in §13 with evidence (or N/A with the audited reason); then push, open the PR, CI on the
          exact head, red team, ready for review.
  HOME-b: b1 → b2, the same discipline.

AUTONOMOUS VALIDATION BUDGET:
  - unit / integration / static: unrestricted, through cast-slots
    (/Users/yuema137/mineworld-worktrees/cast-slots/with-slot.sh), respecting cast-slots/PAUSE.
  - no local full-workspace runs while other lanes are busy (R-LOAD-1); CI on the exact head is the gate.
  - heavy jobs, each once unless a failure gives an independent reason to repeat:
      HOME-a: the base-build parity records (base and head release binaries, ci_parity default profile, four
              worlds) and the M12 counter-run;
      HOME-b: the 30-day before/after parity runs of three worlds and one long record for the baselines
              (precedent ~1 725 s).
  - real LLM / Gate 1: NOT REQUIRED (no model is involved).
  - GPU: none. API / money: none.
  - anything beyond these: stop with a runtime projection before launching.

SPENDING:
  $0. No paid model or API call.

REQUIRED LIVE DOCUMENTATION:
  This document: §13 checkboxes and §18 progress and evidence, kept no more than one milestone stale.

CONTEXT HANDOFF / MEMORY FILE:
  .structured-coding/plans/research-use/handoff.md, in a section for the active PR (HOME-a or HOME-b), initialized
  at the session's start with the fields the working rules list; a previous PR's section is replaced, not appended.

PR CONTEXT INITIALIZATION / AUTHORITY ORDER / CONTINUITY / COMPACTION / RESUME / CLOSEOUT:
  As the working rules' template states, unchanged.

ENDPOINT AUTHORITY:
  - implementation + local validation:  authorized
      source: operator freeze, 2026-12-09, "定稿，开始做", relayed by the coordinator
  - semantic commits:                   authorized; no approval before each commit
      source: CLAUDE.md §3.1 (inside an approved contract); working rules §14
  - branch push:                        authorized for the lane's own branch only; never main; never force-push
      source: CLAUDE.md §3.4, operator grant 2026-11-27
  - PR creation / update:               authorized
      source: CLAUDE.md §3.4, operator grant 2026-11-27
  - CI repair to review readiness:      authorized
      source: CLAUDE.md §3.4; working rules §21
  - merge:                              not the implementation session's. The primary merges under CLAUDE.md §3.4's
                                        conditions (CI green on the exact head with its relevant tests, red team
                                        passed, the primary's own review with a planted mutant caught, no frozen
                                        scope, spending or release action); otherwise explicit operator
                                        authorization. No value here changes this line.

POST-MERGE SYNCHRONIZATION OWNER:
  The implementation session owns this document's PR sections (§13 checkboxes, §18: merge identity, evidence,
  deviations, remaining issues). The primary coordinator owns overall.md and the progress page, tells the MSG-a lane
  to merge main and begin a1 after HOME-a merges, and starts HOME-b in a fresh session.

STOP CONDITIONS (stop the dependent action; go to the coordinator with evidence and the smallest revision):
  - any change to a frozen invariant, fact, field, refusal code, visibility, API signature or the default-world
    list;
  - a needed edit to another pack, the kernel, presence, cognition or a client;
  - base-build parity failing in HOME-a (a world without `home` moved);
  - a HOME-b difference beyond I-H6 after normalization;
  - a test that passes only by loosening an assertion this design states;
  - any spend, or a heavy job beyond the budget above.

LANE RULES:
  No sed -i, no inline python -c, no heredocs, no curl; scripts and commit messages are files (git commit -F).
  Never push main, never force-push, never merge, never tag. Commits end with
  "Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>"; PR bodies end with the Claude Code line. Never the
  `milestone` label. Record local and remote results separately; a test not run is not a pass.

NORMAL STOP CONDITION:
  HOME-a READY FOR OPERATOR REVIEW — DO NOT MERGE (then, separately, HOME-b the same).

STOP CONDITION (ready for review):
  implementation complete + required validation complete (including the heavy evidence above) + PR opened or
  updated + CI green on the exact final head + the red team's review requested.

MERGE AUTHORITY:
  Never by the implementation session.
```


## Revisions

- **r1** (2026-12-09): first draft, from the MSG-a S1 ruling and the audit above.
- **r2** (2026-12-09): the red team's review `_reviews/805-20261209.md` failed r1 on two blockers.
  - **B1, the removability proof was vacuous.** A stripped copy was compared with the bundled world, both run by the
    head binary. The proof is now base-build parity (§10, a2): the head release binary records all four worlds;
    `summary-300` is compared with the base's `baselines.txt`; `ci_parity.py diff` is run against a base-binary
    record; and mutant M12 perturbs worlds that do not enable `home`. The old test became a sanity check of the
    removal path.
  - **B2, MSG-b's "known people who have a home" had no disclosure.** §7 now specifies that `messages` discloses a
    per-known-person boolean `can-receive-letters`, never which home (Q9). Q5 now covers the `visitor` seat: audited,
    no inn or guest room exists, and the recommendation is a home at The Flats. Q10 covers postal locality for a
    sender without a home.
  - **Nits:**
    - "never removed in r1" (§6);
    - `home_of` and `residents_of` make no liveness claim (§8);
    - I-H6 normalizes event ids inside payloads, and names divergence from fact-sequence-keyed randomness as a stop;
    - b1 audits the MCP agent's view tests, goldens and fixtures;
    - a1 (iii) asserts that a refusal records no fact (M13).
- **r3** (2026-12-09): the red team passed r2 with nits.
  - N-r2-1: §7's messages rule is marked PROPOSED; after Q9 the amended `pr-messages-pack.md` is the authority.
  - N-r2-2: `can-receive-letters` is renamed `has-postal-address`, and the text states that a full mailbox or a death
    stays a `message-undeliverable` return.
  - N-r2-3: Q10 (a) carries a note for the messages lane: it reads presence's location.
  - N-r2-4: M12 goes only through `home`'s registration; the shared-constant fallback is dropped.
- **Freeze** (2026-12-09): the operator approved r3 ("定稿，开始做"), with Q1–Q10 as recommended. The edits made at
  freeze are bookkeeping only; no design content changed:
  - the DESIGN FROZEN header and the rulings;
  - §7's Q9 paragraph reduced to a pointer (the messages lane's amendment is the authority);
  - "ruled" in place of "recommended" in §12 and b1, with the visitor counts fixed;
  - §17 finalized.

## 18. Progress and evidence

- 2026-12-09: draft r1 written on `docs/home-pack-design` from `origin/main` e40c664a1. Design only; no
  production code.
- 2026-12-09: r2 addresses the red team's B1, B2 and nits (Revisions). Awaiting the re-review and the operator's
  answers to Q1–Q10.
- 2026-12-09: r2 passed the red team with nits; r3 applies N-r2-1 … N-r2-4.
- 2026-12-09: **DESIGN FROZEN at r3.** The operator answered Q1–Q10 as recommended and approved the freeze
  ("定稿，开始做"). §7 now only points to the messages lane's Q9 amendment. §17 is finalized. Implementation has not
  started; HOME-a begins in a fresh session.

### HOME-a execution (branch `mvp1/pr-home-a-pack`, worktree `impl-home-a`)

- **Session start, 2026-12-09.** Fresh implementation session. Base: origin/main e40c664a1, fast-forwarded to #805's
  design head 7bb9e72fd (this document only). Main had not moved the touched seams since the audit (same commit).
  Handoff initialized in `handoff.md`, section HOME-a.

#### a1 — the pack (evidence)

- **Implementation.** `systems/home/{Cargo.toml, src/{lib.rs, codec.rs, component.rs, event.rs, section.rs,
  system.rs}, tests/home.rs}`; root `Cargo.toml` `[workspace.dependencies]` `mineworld-home`;
  `systems/installed/Cargo.toml` and `src/lib.rs` (`Home => mineworld_home::HomeSystem`, appended last). Sizes:
  `system.rs` 180 lines, every other source file under 90.
- **Bounded deviations.**
  - *`thiserror` not a dependency.* §3 listed it "by the naming precedent", but naming uses it only for its own
    error type; `home` has none (the section decodes through `#[serde(from = "RawHome")]`, which cannot fail beyond
    serde's own messages). An unused dependency would be noise. No behaviour or contract changes.
  - *Extra public items beside §8's API:* the refusal codes as `mineworld_home::code::{HOUSED_AFTER_GENESIS,
    NOT_A_PERSON, NOT_A_PLACE, ALREADY_HOUSED}` (employment's `code` precedent, so a consumer or test matches a
    refusal by constant, not by string), `BIOGRAPHICAL` (naming's precedent), and `AuthoredHome` (the section's
    decoded type, re-exported so the module docs can link it). §8's five items are unchanged in name and signature.
  - *(iii) "the log".* The kernel's reduction is not transactional (`KernelError::FactRefusedByOwner` docs): a
    refused dispatch returns the error and no `Dispatched`, so a host appends nothing. The test keeps the log as a
    host does (genesis plus every accepted dispatch's facts) and asserts its length, last id and `housed` count are
    unchanged after both refusals. M13 (an accepted no-op) is caught by the `expect_err` before that.
  - *Genesis-time refusals (`already-housed`, `not-a-person`, `not-a-place`)* surface from `World::genesis` as
    `FactRefusedByOwner` with `Rejection::System`, exactly as §5 freezes. (No loader path reaches them: two `home:`
    keys are a YAML duplicate-key refusal, and `references` refuses a non-Place key.)
- **Validation (local, macOS arm64, worktree head e40c664a1+working tree, through `cast-slots/with-slot.sh`).**
  - `cargo test -p mineworld-home`: 7 passed, 0 failed (`tests/home.rs`: seeding and API (i), ascending order,
    disclosure (ii), runtime refusal + nothing recorded (iii), second genesis `housed` (iii), not-a-person /
    not-a-place, section decode (iv)). Build + run 32 s cold, under 1 s warm. **PASS.**
  - `cargo test -p mineworld-installed-systems`: 5 passed (the list-equals-manifest and resolution guards).
    **PASS.**
  - `cargo fmt --all -- --check`: clean. `cargo clippy -p mineworld-home -p mineworld-installed-systems --tests --
    -D warnings`: clean. **PASS.**
- **Mutants (each planted, the named test run, then the original restored and byte-compared):**

  | # | Planted | Result |
  | --- | --- | --- |
  | M1 | `discloses` skips the `observer != subject` guard | caught: `a_home_is_disclosed_to_its_own_person_and_to_nobody_else` (Bob is told Alice's home) |
  | M3 | `react` skips the causation check | caught: `a_housed_stated_at_runtime_is_refused_and_records_nothing` (got `already-housed`, expected `housed-after-genesis`) |
  | M4 | `react` skips the `already-housed` check (overwrites) | caught: `a_second_genesis_housed_for_one_person_is_refused_and_never_overwrites` (genesis accepted) |
  | M7a | `residents_of` keeps every home (no place filter) | caught: `seeded_homes_are_reduced_by_their_owner_and_read_through_the_api` |
  | M7b | `residents_of` reversed | caught: that test and `residents_are_listed_in_ascending_order_whatever_order_they_were_housed_in` |
  | M7c | `residents_of`'s sort deleted | **equivalent**, survives by construction: `WorldRead::components` iterates in `EntityId` order ("never in the order they were written", `kernel/src/view.rs`), and ascending `PersonId` is ascending `EntityId`. The explicit sort is kept so the stated order does not rest on a storage detail. |
  | M8 | `RawHome` without `deny_unknown_fields` | caught: `the_section_takes_only_the_map_form_with_its_one_field` (`unit:` ignored) |
  | M13 | the runtime refusal turned into `Ok(vec![])` | caught: `a_housed_stated_at_runtime_is_refused_and_records_nothing` (dispatch accepted) |

  M2, M5, M6, M9 and M12 belong to a2.
- **Review (logic).** Refusal order is causation → person → place → already-housed, as §5 lists it, so a runtime
  `housed` for a housed person reports `housed-after-genesis`, the rule it actually breaks (M3's result shows the
  order is pinned). `seed` builds the `PersonId` from the subject's *world* entity type, so it cannot emit for a
  non-Person; the place goes through `Seeding::resolve(…, Place)`. `discloses` compares `observer == subject`
  before reading anything; it does not depend on what the observer perceives (M1). The reduction is the only write;
  the declaration owns `Home`, emits and subscribes to `Housed`, and declares no dependency (I-H1, I-H4).

#### a2 — the real binary (evidence)

- **Implementation.** `tools/cli/tests/home.rs`, on the `notices.rs` pattern: a scratch copy of
  `worlds/social-cafe` with `  - home` appended after `  - posture` in `systems:` and `home: { place: apartments }`
  appended to `alice`, `bob` and `carol`; `dev` untouched. Five tests, as planned. The file does not depend on
  `mineworld-home`: the expected place id comes from the World Pack loader's key table
  (`WorldPack::read(..).load(..).ids()`), the audience from the wire observation and `mineworld perceived`, and the
  facts from the save's rows (`headless::Tables`).
- **Bounded deviations.**
  - *"The save's key table".* The save stores no key table of its own that a test reads; the established oracle in
    `tools/cli/tests` (`governance_vote.rs`, `routine_places`) is the loader's `ids()`, which is independent of
    `home`. Used here; the claim (the id the loader resolved `apartments` to, not a value `home` reports) holds.
  - *`housed_is_in_nobodys_export` makes its save with one headless day* (`run --headless --seed 7 --days 1
    --save`), as `perceived` needs a save; the server tests make theirs by hosting.
  - *Kill during genesis (§13 a2 item 6), confirmed rather than assumed:* `SqliteBackend::initialize`
    (`persistence/src/sqlite.rs`) writes the manifest and revision 1, with every genesis fact, in one SQLite
    transaction. A kill during genesis leaves no save or a whole genesis; `housed` adds no new case.
- **Validation (local, macOS arm64, through `with-slot.sh`).**
  - `cargo test -p mineworld-cli --test home`: 5 passed, 0 failed, 1.9–2.7 s test time (build 1 min 35 s cold).
    **PASS.**
  - `cargo clippy -p mineworld-cli --tests -- -D warnings`: clean. `cargo fmt --all -- --check`: clean. **PASS.**
  - Linux / Windows: CI on the PR head (recorded separately below when it runs).
- **Mutants (planted in the pack, the a2 test run, the original restored and byte-compared):**

  | # | Planted | Result |
  | --- | --- | --- |
  | M1 | `discloses` skips the self guard | caught: `own_home_through_the_server` ("her housemate, beside her, is not told her home": got Alice's PlaceId) |
  | M2 | `housed` emitted `Entities{person}` | caught: `housed_is_in_nobodys_export` (alice's export lists `housed`) |
  | M5 | `references` returns nothing | caught: `genesis_refusals_by_validate` (got the generic `SectionRefusedByOwner … PreconditionFailed` for `place: alice`) |
  | M6 | `CARRIED_BY` includes `Place` | caught: `genesis_refusals_by_validate` (got `SectionRefusedByOwner` for `places/cafe.yaml`, not `SectionNotCarriedHere`) |
  | M9 | the reduction moved into `seed` | **not plantable**: `AuthoredSection::seed` receives `Seeding`, whose only world is a `&WorldRead`, and returns emissions; a write at load does not compile, and genesis facts are the kernel's only way to seed state (`World::genesis` docs). The type system owns this class. `kill_and_resume` still shows `Home` restored after SIGKILL and `mineworld replay` verifying the save. |
- **Review.** No test reads an expected value from `home`'s API (the CLI crate has no `mineworld-home`
  dependency). The fixture's `dev` has no section: only alice, bob and carol are appended, and
  `housed_is_in_nobodys_export` asserts the three `housed` are about exactly alice, bob and carol. The bundled
  `worlds/social-cafe` carries no `home:` on this base, so the copy starts from no section at all.

#### a2 — base-build parity and M12 (evidence; I-H5, AC-H6, red team B1)

Recorded in the a3 commit, because the heavy job ran after the a2 test commit; the binary it measured is the a2
head (a3 changes documentation only, and no binary embeds any of it).

- **Commits.** Base: `e40c664a1` (origin/main, own worktree `impl-home-a-base`, detached). Head: `9241f4b20` (a2;
  the a1 code with the a2 tests; the working tree held only uncommitted documentation, none compiled in).
- **Commands** (each through `cast-slots/with-slot.sh`, once; Python 3.12, because the system `python3` 3.9 lacks
  `tomllib` — the first base attempt stopped there, before recording anything, and was rerun with the binary already
  built):
  - `cargo build --release -p mineworld-cli --bin mineworld` in each worktree;
  - `python3.12 scripts/ci_parity.py record --binary target/release/mineworld --out <record>` (default profile:
    validate, 300 days in memory seed 7, 30 days with a save), all four bundled worlds;
  - `python3.12 scripts/ci_parity.py diff <base record> <head record>`;
  - each world's `summary-300` key compared with `scripts/baselines.txt` at the base.
- **Platform and wall time.** Darwin arm64, rustc 1.97.1. Base: build 115 s, record 330 s. Head: build 123 s,
  record 284 s. M12: build 59 s, record 421 s.
- **Result: PASS.**
  - `ci_parity.py diff base head`: "no world differs" (exit 0), over every key of all four worlds
    (`summary-300`, `summary-30s`, and every stored table of the 30-day save).
  - Head `summary-300` equals `baselines.txt` for every world: bodies-yard `336 5c478406…`, lakeside
    `366 bdcdbb13…`, market-town `405 cf34cda3…`, social-cafe `363 379bb0fc…`.
- **M12: caught.** Planted through `home`'s own registration only: `mineworld_home::HomeSystem` added to presence's
  `ArrivalResolver` extension line in `systems/installed/src/lib.rs`, with a resolver that stops every arrival
  within one place at its starting point. That catalog is registered by every host and consulted on every arrival
  of every world with `presence` (all four), unconditionally; the resolver ignores whether the world enables `home`.
  No other file or constant was touched. `ci_parity.py diff base m12` exits 1, naming **every** world, e.g.
  "world bodies-yard differs … summary-300 first differs at line 1: old: 'day 1 revision - facts 4316'; new: 'day 1
  revision - facts 5576'"; every world's `summary-300` differs from `baselines.txt` (bodies-yard `329 8095a9bd…`,
  lakeside `362 3cdccfd8…`, market-town `396 30e77327…`, social-cafe `355 b451c9b3…`). The mutant was then
  removed (both files byte-equal to the a2 commit) and the release binary rebuilt from the clean head.
- **Evidence files** (durable, outside the repository): `/Users/yuema137/mineworld-worktrees/_evidence/home-a/`
  `{base,head,m12}.record`, `diff-base-head.txt`, `diff-base-m12.txt`, the build and record logs, and the scripts
  `base-record.sh`, `head-record.sh`.

#### a3 — documentation and the decision record (evidence)

- **Implementation.** `systems/home/README.md`; a `home/` row in `systems/README.md` (and its count, now fifteen);
  `docs/MODULE_SPEC.md` §4.1: `home: { place: apartments }` in the person-file example and a `home` row in the
  section table with the section's rules, refusals, fact, component and disclosure; `docs/decisions/ARC-388.md`
  and its `INDEX.md` row; `docs/reference/` regenerated (`mineworld reference --out docs/reference`): `sections.md`
  gains `home`, `README.md` lists it, and `schema/section-home.schema.json` is new.
- **ARC id.** ARC-381 is reserved (A-1), ARC-384 … 386 are taken on open research branches and ARC-387 on the
  local-runner CI branch (`git log --all -S`); ARC-388 was free on every branch at commit time.
- **Validation (local).** `cargo test -p mineworld-cli --test reference`: 9 passed (the drift check). **PASS.**
  `scripts/check_decision_ids.py`: "286 decision ids, all distinct; index current". `scripts/check_doc_headings.py`:
  "274 numbered sections across 375 documents, none duplicated". **PASS.** The generated `sections.md` lists `home`,
  written in `people/<key>.yaml`, read by the `home` system, with §4's field documentation.
- **Review.** Terminology against `CORE_CONCEPTS.md`: Person, Place, Component, Relation, Organization, System Pack
  used as defined; "memory home" kept distinct and always written in full (ARC-388). No requirement lives only in a
  README: the rules are in `MODULE_SPEC.md` §4.1, ARC-388 and this design; the READMEs orient and link.

### HOME-b execution (branch `mvp1/pr-home-b-worlds`, worktree `impl-home-b`)

- **Session start, 2026-12-09.** Fresh implementation session. Base: origin/main 672c2003c (HOME-a #808 merged).
  Handoff section HOME-b replaces HOME-a's in `handoff.md`. Evidence directory (durable, outside the repository):
  `/Users/yuema137/mineworld-worktrees/_evidence/home-b/`, with every script under `scripts/`.

#### b1 — homes in Social Café, Market Town and Lakeside (evidence)

- **Implementation.**
  - 32 person files gain `home: { place: … }` directly after `routine:`, with a one-line comment (two for the
    visitor), inserted by `scripts/add_homes.py`, which checks each file's routine's last part names the stated
    place (label `home`, or `stay` for the visitor) before writing anything: Social Café and Market Town
    `{alice, bob, carol, dev, erin, felix, grace, hana, ivan, otto, visitor}` → `apartments`; Lakeside
    `{alba, bruno, celia, elin, greta, ines}` → `cottages`, `{dario, finn, hugo, nils}` → `boathouse`. `wanderer`
    and bodies-yard untouched. The eleven Market Town files receive the same lines as Social Café's.
  - `worlds/{social-cafe,lakeside}/world.yaml`: `home` appended last, with a comment; `worlds/market-town/world.yaml`:
    appended after `posture`, the end of the generic tail that follows the six market packs. Market Town's header
    (its list of market-appended sections) is unchanged: `home:` is one of Social Café's own sections.
  - `docs/decisions/ARC-35.md`: note of 2026-12-09, `home` joins the allow-list (Q5).
    `tests/acceptance/tests/ac1_composability.rs`: `GENERIC_PACKS` gains `"home"` with its doc-comment history.
  - `worldpack/tests/social_cafe.rs`: `home:` joins the stripped keys and `  - home` the stripped systems of
    `sections_do_not_move_the_facts_stated_before_them`; `the_pack_says_what_world_it_is` lists
    `Capability::Home` last (an exact-list assertion, updated, not loosened).
  - New `worldpack/tests/homes.rs` (`every_resident_lives_where_their_routine_says_home`), with `mineworld-home`
    a dev-dependency of `mineworld-worldpack`: the three real packs loaded through the real loader and kernel;
    `home_of` for every person against the routine's `home` part read from the person file's YAML (the visitor's
    `stay`), the home's `residential` tag as the world records it, and the people without a home equal to §12's
    list (`wanderer`, `wanderer`, none).
  - READMEs (human orientation): `worlds/social-cafe/README.md` gains a `home` bullet (its stale count "ten
    systems" replaced by "systems that include these"); `worlds/lakeside/README.md`'s bundled-pack row gains
    `bodies, posture, home` (the first two were already enabled and missing from the row).
- **Tests that read these worlds' exact history (§13 b1 item 6), each re-recorded from a real run, never by hand:**

  | File | Test | Moved | How re-recorded |
  | --- | --- | --- | --- |
  | `tools/cli/tests/fixtures/decisions/social-cafe-seed-7-30-days.txt` | `decisions.rs` `with_no_decision_list_run_prints_what_the_base_printed` | every day's count +11 (30 of 30), one `facts housed 11` line, the `history` line | this build's own in-memory `run` (`scripts/regolden-decisions.sh`); doc comment extended |
  | `tools/cli/tests/fixtures/pre-n2-market-town/run-seed-7-days-2.txt` | `sleep_until.rs` `residents_decide_exactly_as_before_sleep_until` | day lines 3925 → 3936, 7562 → 7573, one `facts housed 11` line | the SOURCE.md's withheld-offer method: a local, uncommitted debug build with `offered()` returning `vec![sleep]` (`scripts/regolden-sleep-until.sh`), reverted after (`git diff` of `systems/` empty); the unmodified build printed the identical 89 lines (the failing assertion's left side); SOURCE.md table hash and a dated paragraph |
  | `tools/cli/tests/fixtures/lakeside/doorways-only-30d-seed7.txt` | `lakeside_bodies.rs` `without_bodies_only_the_doorways_moved` | every day's count +10 (30 of 30), one `facts housed 10` line, the `history` line | the test's own output, captured by a temporary, uncommitted write in the test (reverted; the file is byte-equal to main); a dated `# reason` line |
  | `tools/cli/tests/fixtures/posture_life/{lakeside,market-town,social-cafe}-seed-7-3-days.txt` | `posture_life.rs` `a_world_without_posture_decides_as_before` | every day's count +10 / +11 / +11, one `facts housed N` line each, the `history` line | the test's writer (`MINEWORLD_WRITE_NO_POSTURE=1`); independence check repeated with the posture System Pack withheld (local, reverted; `validate worlds/market-town` refused for want of `posture`): **PASS byte for byte**; SOURCE.md dated paragraph |
  | `tools/cli/tests/inspect.rs` | `inspect_reports_a_run_s_save_and_every_cause_in_it_resolves` | the `systems` line of a Social Café save gains `home v1` | the exact line updated |

  No test hardcoded a genesis length or an event id of these worlds (`git grep` of `tools/cli/tests`,
  `worldpack/tests`, `tests/acceptance`, `packages/tests`: every genesis count is computed from the loaded pack).
- **Deviation (bounded): the summaries differ by more lines than "one `facts housed N` line".** §13 b1 says the
  printed summaries differ only by that line. In fact every `day N … facts F` line's cumulative count is exactly N
  higher (the counts include genesis) and the `history` line's count and fingerprint move. Both are arithmetic
  consequences of the N added genesis facts, not behaviour; every revision count, consult, request, fact-type and
  activity line is identical. The fact-level comparison below is the I-H6 proof; the summary claim is restated
  here, and b2's reason lines say it this way.
- **I-H6 default parity (heavy job, once; `scripts/parity-runs.sh` through `with-slot.sh`).** One release binary,
  built at 672c2003c (`cargo build --release -p mineworld-cli --bin mineworld`, 2 min 8 s; copied to
  `mineworld-672c2003c`), because HOME-b compiles nothing into it (no world is embedded in the binary). "Before" ran
  copies of the three base worlds (`before-worlds/`), "after" the edited ones: `mineworld run <world> --headless
  --seed 7 --days 30 --save <dir> --packs entities --packs presentation/mineworld-default`. Wall: social-cafe 12 s,
  market-town 18 s / 17 s, lakeside 7 s each. Darwin arm64.
  - *Comparison* (`scripts/ih6_compare.py BEFORE AFTER N`): reads every fact of each save (the `facts` table and every
    sealed block's facts frame, decompressed with `zstd`), decodes each envelope and its inner payload, drops
    AFTER's `housed` facts (must number N, all `world_genesis`), pairs the rest one to one in order, and requires
    each pair equal after normalization: the envelope id is mapped, and any other differing value anywhere (envelope
    or inner payload) is accepted only if it is an event id that maps exactly to BEFORE's value; each such field path
    is reported. It also requires the manifests to differ only by the instance and by added composition entries.
  - *Result: **PASS** in all three worlds* (`ih6-<world>.txt`):

    | World | Facts before / after | `housed` | Embedded ids normalized | Composition |
    | --- | --- | --- | --- | --- |
    | social-cafe | 125 169 / 125 180 | 11, ids 51…99 (interleaved with other genesis facts) | `caused_by.event` × 20 933 | 12 → 13 entries; only `home` v1 added |
    | market-town | 109 625 / 109 636 | 11, ids 120…213 | `caused_by.event` × 15 246 | 22 → 23; only `home` v1 added |
    | lakeside | 99 126 / 99 136 | 10, ids 65…120 | `caused_by.event` × 17 126 | 15 → 16; only `home` v1 added |

    The only place an event id is embedded in these logs is `caused_by.event`; no inner payload cites an event that
    moved. No residual divergence, so no stop.
  - *Counterfactual* (`ih6-counterfactual.txt`): a copy of Lakeside's "after" save with one fact's `emitted_by`
    changed fails with "first divergence at before 92470 / after 92480: fact.provenance.emitted_by". The comparison
    is load-bearing.
- **MCP agent audit (§13 b1).**
  - `clients/agent/tests/`: no test asserts an exact component list, an inspect payload or a byte budget for a
    seat's *own* entity in these worlds. The live-server tests (`test_play_*.py`, `test_mcp_same_answers.py`) look
    components up by type (`display-name`, `posture-state`, `asks`, `item-catalogue`, `loose-objects`) or inspect a
    place; `test_play_market_mcp.py` asserts that inspecting *another* person (Grace) shows none of a set of private
    components, which `home` cannot enter (it is disclosed only to its own person, I-H3). `test_roles.py`'s budget
    line inspects a place.
  - `golden/play_prompt.txt` is the static `play` prompt (no world data). The recorded fixtures
    (`fixtures/market-town-*.json`, `social-cafe-*.json`, `renamed-sit-points.json`; `SOURCE.md`) are frozen inputs
    of the view tests, written only by `record.py` / `record_sit_points.py` run by hand; no test compares them with
    a live server. Nothing to re-record, and no expectation changed.
  - Cognition: the perceived streams are unchanged except for event ids (I-H6; `housed` is system-internal, so it
    is in no stream), and `situation.py` reads only the components it names. No cassette or golden is re-recorded
    here; the CI cognition selection is the check (recorded below when it runs).
- **Validation (local, macOS arm64, through `with-slot.sh`; logs `b1-tests-1.log`, `b1-tests-2.log`).**
  - `cargo test -p mineworld-worldpack`: 159 passed, 0 failed (all 17 targets, `homes` 1 and `social_cafe` 16
    among them). **PASS.**
  - `cargo test -p mineworld-acceptance --test ac1_composability`: 17 passed. **PASS.**
  - `cargo test -p mineworld-cli --test sleep_until` (2), `--test decisions` (7), `--test lakeside_bodies` (4),
    `--test posture_life` (7, 1 ignored), `--test inspect` (4): all passed after the re-recordings. **PASS.**
    (Before them, `residents_decide_exactly_as_before_sleep_until` failed exactly by the housed lines, as expected.)
  - `cargo fmt --all -- --check`: clean. `cargo clippy -p mineworld-worldpack -p mineworld-acceptance -p
    mineworld-cli --tests -- -D warnings`: clean. **PASS.**
  - No local full-workspace suite (R-LOAD-1); the CI impact selection is broad for `worlds/`.
- **Review (logic).** AC-1: Social Café enables `home` itself, so its `home:` sections are base fields; Market Town
  holds each byte for byte and lists `home` after the six market packs, so check 3's delta is still "Social Café +
  configuration" (and `check_3_the_world_delta` passes). No person outside §12 gained a home: the insertion script
  names exactly 32 files, and `homes.rs` asserts the homeless set per world. `home` was appended last in every
  `systems:` list, so no earlier reducer order moved — confirmed by I-H6 (every non-`housed` fact equal). No
  pack, kernel, presence, cognition or client file is changed; the temporary patches to `systems/sleep` and
  `systems/installed` used for re-recording were reverted before commit (`git diff -- systems/` empty).
- **Mutants (on the b1 commit 3caa87032; `scripts/mutants.py` plants each, runs the named test, restores `worlds/`
  with git; `mutants.log`):**

  | # | Planted | Result |
  | --- | --- | --- |
  | M10 | Market Town's `bob` lives at `cafe`, Social Café's at `apartments` | caught: `check_3_the_world_delta` ("people/bob.yaml: `home` differs from Social Café's") |
  | M11 | `carol`'s home is `park` in both towns (so AC-1 stays equal), their routine's `home` part The Flats | caught: `every_resident_lives_where_their_routine_says_home` ("social-cafe/carol: home is park, the routine's home part is at apartments", and the same for market-town) |
  | M14 (added) | the `wanderer` gains a home at The Flats in both towns (their routine says `stay`, so only the homeless list can see it) | caught: the same test ("the people without a home are [], §12 rules [\"wanderer\"]") |

  Each file was restored and the tree was clean afterwards.

#### b2 — baselines re-recorded (evidence)

- **Long record (heavy job, once; `scripts/long-record.sh` through `with-slot.sh`).** On the b1 commit 3caa87032,
  which is main 672c2003c plus b1 (main had not moved: `git fetch`, `HEAD..origin/main` empty). `cargo build --release
  -p mineworld-cli --bin mineworld` (59 s), then `python3.12 scripts/ci_parity.py record --binary
  target/release/mineworld --profile long --out long.record --timings long-timings.json`: bodies-yard 207.6 s,
  lakeside 227.9 s, market-town 807.6 s (the machine was shared with other lanes), social-cafe 405.8 s; **1 649 s** in
  all. Darwin arm64, rustc 1.97.1.
- **Write.** `python3.12 scripts/ci_parity.py baseline write long.record scripts/baselines.txt`, then one reason line per
  moved section, added by `scripts/add_reasons.py` after each section's last reason. No number edited by hand.
- **Result: PASS.**
  - Only the social-cafe, market-town and lakeside sections moved (18 key lines); every bodies-yard key is
    unchanged (no bodies-yard line in `git diff`, and `baseline check` before the write listed no bodies-yard key).
  - Each world's `summary-300`, `summary-1000` and `summary-300s` is exactly one line longer (lakeside 366 → 367,
    1090 → 1091, 365 → 366; market-town 404 → 405, 1129 → 1130, 403 → 404; social-cafe 363 → 364, 1087 → 1088,
    362 → 363), and the record holds that line, `facts housed N` (10, 11, 11), in each summary of each world. The
    `facts-300s`, `journal-300s` and `sealed-300s` row and block counts are unchanged; their digests move with the
    shifted event ids and the genesis composition.
  - `python3.12 scripts/ci_parity.py baseline check long.record scripts/baselines.txt`: "baselines PASS" (4 worlds,
    6 keys each).
- **Bounded deviation: the reason line names the branch, not "#<n>".** §13 b2 wrote "HOME-b #<n>". The PR number
  does not exist until the branch is pushed, and adding it afterwards would be a second acceptance-affecting push and
  CI run for one word. The line names `mvp1/pr-home-b-worlds` and ARC-388 instead (the FG-a and SR-b reason lines
  name no number either); the PR number is in this ledger and the PR.
- **Review.** The reason lines claim only what the b1 comparison shows: N system-internal `housed` facts, `home` v1
  in the composition, shifted event ids, no later fact's type or payload moved (the 30-day normalized comparison;
  300- and 1000-day logs were not compared fact by fact, which would need a base long record beyond the budget), one
  added summary line and day counts higher by N. The cross-platform equality of the written keys (§13 b2 item 4) is
  left to the nightly's long records on its other platforms (`ARC-49`); it is not claimed here.

#### CI on PR #818 — first head feb230bba (remote, recorded separately from the local runs)

- Run 48496546710 (full selection: `worlds/` is a content root). The cargo test, python and platform legs that had
  finished when it was read passed on all three systems; the cli tests below failed on Linux and Windows and in the
  removability shards. Every failure was a test that reads Social Café or Market Town by exact text and was not in
  the local targeted set; none is a behaviour change:
  - `tools/cli/tests/home.rs` (HOME-a's five tests): the fixture appended `home` and three `home:` sections to a copy
    of the bundled Social Café, which now has both ("enables the system 'home' twice", a duplicate `home` key). The
    fixture now first removes the bundled homes (`without_bundled_homes`: `  - home` out of `systems:`, every
    person file's `home:` line out), so each test starts from no section, as it did on HOME-a; the removal test
    takes `home` out of `systems:` by its one line instead of copying the bundled manifest back. Every assertion is
    unchanged (three `housed`, about alice, bob and carol; dev without a home).
  - `social_composition.rs` `without_schedule…`, `without_group_activity…` and `commands.rs`
    `validate_reports_the_world_the_pack_describes_and_succeeds`: exact `systems` lines gain `home v1` / `home`.
  - `variants/mod.rs` `governed` (all six `governance_vote` tests) and `governance_vote.rs`: governance was inserted
    after `  - posture\n\n`, which is now followed by `home`; it is now inserted after `  - home\n\n` (and removed
    from after it), still last.
- Local after the fix (macOS arm64, slot): `cargo test -p mineworld-cli --test home --test commands --test
  governance_vote` 5 + 4 + 7 passed; `--test social_composition` the two failing tests passed; fmt and clippy
  (`-p mineworld-cli --tests -D warnings`) clean. **PASS.** CI on the new head is recorded below when it runs.

#### Red team and merge with main (2026-12-10/11)

- The red team passed #818 (`_reviews/818-20261210.md`); the coordinator's planted mutant (alba's home removed) was
  caught. CI on 53e3fa6cc was green (run 48513816747: 52 pass, 0 fail, 13 skipped). The PR then became CONFLICTING:
  main gained #796 (G20-A1, conversation v6, baselines' sealed-300s re-recorded), #780 and #787.
- **Merge ce24dc4d9** (origin/main 4ec7cddc5). Conflicts resolved as a combination: `inspect.rs` and
  `social_composition.rs` systems lines carry `conversation v6` and `home v1`; `scripts/baselines.txt` took main's text
  and was re-recorded; #796's new `variants::quiet_cafe` inserts governance after `home`, as `governed` does.
- **Evidence (one slot, serially; `scripts/remerge-evidence.sh`, `_evidence/home-b/remerge/`).** Release build of the
  merge (1 min 51 s); Darwin arm64.
  - *I-H6 on the new main: PASS.* 30-day seed-7 runs of main's three worlds (`main-root/`, `git archive origin/main`)
    and the merge's, same binary, compared by `ih6_compare.py`: social-cafe 125 169 / 125 180, market-town
    109 625 / 109 636, lakeside 99 126 / 99 136; only the 11 / 11 / 10 `housed` facts and the `home` v1 composition
    entry differ; `caused_by.event` the only embedded id.
  - *One long record of ce24dc4d9:* 1 766 s (bodies-yard 242.9 s, lakeside 240.5 s, market-town 830.6 s, social-cafe
    rest). `baseline check` against main's `baselines.txt`: bodies-yard equal in all six keys (the merged binary
    reproduces main), the three worlds differ in all six.
  - *Every moved key explained, two ways.* (a) Against HOME-b's own record on 672c2003c (53e3fa6cc's keys) only
    `sealed-300s` differs in the three worlds, which is #796's conversation v6 composition, exactly as #796's reason
    lines say of main. (b) Against main's own record: `main_summaries.py` ran main's worlds in memory for 300 and
    1 000 days with the same binary; each digest equals main's `summary-300` / `summary-1000` key (so these are main's
    own lines), and the merge's record differs from them only by one `facts housed N` line, every day line's count
    +N and the `history` line's count +N (its fingerprint moves with the event ids): **PASS** for all six summaries.
    `summary-300s`, `facts-300s`, `journal-300s` and `sealed-300s` follow from (a) and the I-H6 fact comparison.
  - `ci_parity.py baseline write`, the reason lines rewritten (`scripts/add_reasons.py`) to cite ce24dc4d9 and both
    comparisons; `baseline check` against the new file: **PASS**.
- **Local targeted tests on the merge (slot): PASS.** cli `inspect` 4, `social_composition` 5, `region_while` 2,
  `governance_vote` 7, `home` 5, `commands` 4, `decisions` 7, `sleep_until` 2; worldpack `homes` 1, `social_cafe` 16;
  `ac1_composability` 17; fmt and clippy clean. CI on the pushed head is recorded on the PR.

#### Second merge with main (2026-12-11)

- Main gained #817 (Python tests and the Python SDK) and #792 (README rewrites) since f49211e46; #816 (messages) was
  not on main. The merge conflicted only in `worlds/social-cafe/README.md`: #792's rewrite was taken and HOME-b's
  facts re-added (`home` in its pack list; ten residents at The Flats, the visitor lodging, the wanderer homeless).
- **No compiled behaviour changed, so nothing was re-recorded.** `git diff --name-only f49211e46` of the merge, other
  than Markdown: `cognition/lm-controller/tests/{realserver,test_controller_resilience}.py`,
  `sdk/python/src/mineworld_sdk/{errors,session}.py`, `sdk/python/tests/test_session_state.py`. No Rust source, no
  `Cargo` file, no world data file (only the README) and no script changed, so the binary, every world's history,
  `scripts/baselines.txt` and the goldens are those evidenced for f49211e46 (I-H6 on the main of that merge, the long
  record, `baseline check` PASS). `check_doc_headings.py` and `check_decision_ids.py` pass.
