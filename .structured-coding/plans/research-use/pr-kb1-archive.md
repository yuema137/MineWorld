# PR KB-1: a place where people can look up the town's records (the `archive` pack)

## DESIGN FROZEN (operator approved 2026-12-29, item 15)

The operator's words, in this order: "全部同意" (all agreed), and "我看了 [the progress page] 方向基本都同意，但是要注意generic 不要hardcode"
(I have read it and agree with the directions, but mind: generic, do not hardcode). So the design is approved as recommended, on
one condition: **generic, nothing hardcoded**. §6.1 says how this design meets it. Progress is recorded in §11.

**Earlier rulings this changes:** the first two rows of §9, both technical lines of `shared-knowledge.md` (frozen 2026-12-24): a
text filed by a pack may have 215 bytes instead of 200, and `governance-configured` is a second for-the-record kind.

**Revision r4 (2026-12-29),** after the approval and inside it: the reading speed and the number of kept versions became
parameters (§6.1); a provision may now change by the author's schedule, without a ballot (`ARC-385`), and may change the output of
a shift (`ARC-386`), so §§5.1 and 5.3 say what the records then hold.

**Direction:** `shared-knowledge.md` (`DIRECTION FROZEN`, operator, 2026-12-24, #883), cited as *SK*. This document decides how
KB-1 is built. Where it departs from SK, §9 says so.
**Audit base:** `origin/main @ a4ecefa15`, with FR-1 cited as `[FR-1]`. The seams of §5 were read again at `e518a3777`; C1 reads the
rest of §2 again before its first edit.
**All on `main` now:** FR-1 (#861), K-1 (#894), MA-2a (#912: `LessonProvider`), BT-a (#965: the shared clause and the grouping core of
the lateness terms).
**Binding:** SK §§2, 6.4; `ENGINEERING_RULES.md` §23; `CORE_CONCEPTS.md` INV-4, 6, 7, 11, 13; `ARC-28`, `34`, `43`, `61`, `62`,
`380`, `396`.
**Records this PR writes:** `ARC-410` (the pack and its access rule), `ARC-411` (filing by the facts' owners), `DEP-180` (no search
library).

---

## 1. Outcome

A Market Town variant, headless, with no language model:

1. The café keeps the **town records**, under *Rules*, *Ballots* and *Opening hours*. They fill themselves from what the town's
   own packs publish.
2. Erin has no job. In the café she takes the act "look up Rules in Town records". It takes a little over two minutes.
3. She, and only she, perceives:
   > I looked up Rules in Town records: 2 entries, 2 read.
   > "Fines for lateness at The Daily Bean", filed Day 1 07:00: "While it is in force, for 2 employees: a shift started late or
   > missed costs $0.05 for each started minute, at most $3.00 a shift."
   > "Fines for lateness", filed Day 1 07:00: "It is not in force."
4. A ballot passes. The second entry gets a new version. Whoever looks it up later reads the new one; Erin's memory still holds
   what she read.
5. A save and restart at any point, also in the middle of a look-up, changes nothing.

**Not in KB-1:** free words and search (KB-2); client panels (KB-3); any text written by a person (KB-4); reference texts (KB-5);
use away from the Place (KB-6); a paid run; switching it on in a shipped world.

## 2. Audit

| Question | Finding | Source | Consequence |
| --- | --- | --- | --- |
| In which order are genesis facts applied? | All are recorded first and applied in order. What Systems state in reaction is applied **after all of them** | `kernel/src/dispatch.rs`, `genesis`, `reduce` | §3.3: the order of `configure:` need not matter |
| Can `employment` count staff when it is configured? | **No.** Configuration comes before the people's sections, so nobody is hired yet | `worldpack/src/load.rs`, `initial_facts` | §5.3: one more internal fact |
| Are names known when a shop's hours are stated? | **No.** Organizations' sections come before places' | same | §3.4: names are printed one step later |
| Can the archive tell `terms-published` from `notice-requested`? | Not by visibility: both are system-internal | `[FR-1]` `terms.rs` | §3.2: the for-the-record list (B1) |
| How long may a line be? | A wording holds 280 bytes. A longer one is shortened at its **end**, where the largest fine stands | `[FR-1]` `contracts/src/wording.rs`, `Wording::fit` | §4.3: budgets, so that this never happens |
| How long is the longest clause of the terms? | 169 bytes | #895 §3.3 | §4.3 |
| Is a provision in force from the start announced? | No Public fact says so. Only `governance-configured`, system-internal, holds it | `systems/governance/src/system.rs` | §5.1 |
| Do shop hours or staff change during a run? | No. Both are stated only at genesis | `economy/src/section.rs`, `employment/src/section.rs` | §5.2, §5.3 |
| Is there a comparable act at a Place? | `survey-prices`: a complete offer, judged against the actor's Place | `systems/price-survey/src/system.rs` | §4.1 follows it |
| Does an act nobody knows reach every Controller? | Yes, as a complete offer with its owner's words | `ARC-34`, `[FR-1]` | no Controller code changes |
| How do several packs implement one trait? | An extension catalog, written once per process | `ARC-62`, `relationships/src/decay.rs` | §3.2 |

## 3. Filing

### 3.1 Crates

| Crate | Holds |
| --- | --- |
| `systems/archive` | the System: configuration, entries, look-up, wording, the lesson |
| `systems/archive/filing` | only what a filing pack needs: `Filer`, `Filing`, `register_filers`. It depends on contracts and kernel alone |

`governance`, `economy` and `employment` link the small crate, not the pack. Precedents: `systems/messages/postage` and
`systems/employment/notice-requests`. The archive links none of the three.

### 3.2 The trait

```rust
pub trait Filer: Send + Sync {
    /// The pack that files. It is handed only facts that this pack itself stated.
    fn system(&self) -> SystemId;
    /// What a heading may list, such as `governance.ballots`. Unique in the build.
    fn topics(&self) -> Vec<Topic>;
    /// The kinds of fact `file` reads.
    fn kinds(&self) -> Vec<EventTypeId>;
    /// Those of `kinds` that are system-internal and stated for the record. Empty by default.
    fn for_the_record(&self) -> Vec<EventTypeId> { Vec::new() }
    /// Pure. What `fact` leaves in the records; usually nothing.
    fn file(&self, fact: &EventEnvelope, world: &WorldRead<'_>) -> Vec<Filing>;
}

pub struct Filing {
    pub topic: Topic,
    /// The owner's stable name for the subject. The same key again is a new version, not a second entry.
    pub key: FilingKey,                 // at most 96 bytes
    pub title: Vec<TitlePart>,          // Words(String) | Name(EntityId)
    pub text: String,                   // `{0}`, `{1}` … refer to `values`
    pub values: Vec<WordingRef>,        // amounts, instants and durations; never an entity
    pub by: Option<OrganizationId>,
    pub state: FilingState,             // Current | Withdrawn
}
```

**What the archive lets a filer see (B1).** It checks the fact *before* it calls `file`, in this order:

1. The fact was stated by the filer's own pack. Otherwise the filer is not asked.
2. The fact is `Public`; **or** it is `SystemInternal` and its kind is on `for_the_record()`. Otherwise the filer is not asked.

A fact for a place, for participants or for named people therefore never reaches a filer, and neither does `notice-requested`,
which holds private terms and is on no list. This is a rule of the archive, not a promise of the filer.

**What the archive refuses in a filing**, as a defect of the filing pack, by name: a topic the filer does not declare; a name that
is not a Place's or an Organization's, so **no person is ever named**; a value that is an entity; a text over 215 bytes, of more
than one line, or with a stray brace.

**What a withdrawal carries.** A withdrawal names only topic and key. The archive keeps the current version's title, text and
values, and adds the time.

**What files nothing:** a filing that says exactly what the entry's current version says, and a withdrawal of an entry that was never
filed. Withdrawing an entry that is already withdrawn files nothing. A pack may therefore state its whole position again without making new versions.

**Kinds.** The archive's declaration lists the union of all `kinds()`, through `subscribing_to_kinds` (K-1). `install` panics, by
name, if no catalog was registered, as `posture` does.

**Gate tests in `systems/installed`**, since K-1 cannot notice a misspelled kind:
- every kind a filer lists is declared by that filer's own pack;
- a listed kind that is declared internal is on `for_the_record()`, and the other way round;
- `for_the_record()` of the whole build equals a list written in the test: `governance-configured` and `terms-published`. Adding
  one is a change a reviewer must see.

### 3.3 From a fact to an entry

```text
a fact of a listed kind        the archive asks the filer, and states one `entry-filed` per filing
entry-filed (system-internal)  applied one step later: names printed, version stored under every heading that lists the topic
```

- **The order of `configure:` does not matter.** `governance-configured` may be applied before `archive-configured`. The filing is
  still placed correctly, because `entry-filed` is applied after all genesis facts. SK §3.1 wanted to refuse such a world; there
  is no need.
- After the configuration is known, a filing whose topic no heading lists states nothing, so the log gains no noise.
- **The archive enabled without its configuration:** the first `entry-filed` is refused, naming `configure/archive.yaml`.
- `entry-filed` is caused by the fact it reports, so a researcher can go from an entry to its origin.
- Filing tells nobody anything. It is not news (SK §6.1).

### 3.4 Printed names

FR-1 keeps names as references, and a reader who never learned a name reads "somewhere". On a public record this is useless:
"somewhere sells from 06:00".

**A name in a title is printed**, like ink on paper. When `entry-filed` is applied, the archive replaces each `Name` by the
subject's default name from `naming`, and stores the result. Every reader sees the same title.

- **Only titles hold names.** The text holds none. So no name can push a number out of the text.
- **A name stays as printed.** If something is renamed later, the old version keeps the old name.
- **It reveals a name on purpose:** whoever reads the record learns that a place of this name exists. They do not learn where it
  is, and no map or display name is disclosed.
- **No name:** "a place with no name". This also covers a world without `naming`, and Organizations until FR-3.
- A brace in a name is printed as a round bracket, since braces mark references.
- Title limit: 64 bytes as encoded in JSON, because #885 keeps the title in a row of that size. A longer title loses the end of
  its longest **name or quoted title**, marked with "…". Fixed words, such as ": opening hours", stay.

This is an exception to I-FR-5 (no names in a wording's text), only for the archive's quotation of an entry. `ARC-411` records it.

### 3.5 State

| Process | Holds | Written |
| --- | --- | --- |
| `archive` | the configuration; for each heading its pages, entry count and next entry number | when an entry is new, or a page begins |
| `archive-page` | at most 64 entries of one heading, each with its key, current version, the earlier ones that `keep_versions` allows, and how many there ever were | when one of its entries changes |
| `looking-up` | one per person looking something up: the reader, the Place, and the words to be read (§4.2) | at the start of a look-up |

- **An entry moves to the newest page when it gets a new version.** Pages therefore run from old to new, and a look-up reads only
  the newest ones, whatever the size of the archive. Within a page the order is newest filing first, then the higher entry number.
- **An empty page is removed.** Entries that move leave gaps in old pages. A page with none left is ended, and leaves its heading's
  list.
- **`keep_entries`** (default 1,000 per heading): beyond it the entry with the oldest filing leaves the shelf. The log keeps
  everything (INV-11).
- All three Processes belong to the archive alone (INV-7).

## 4. Looking something up

### 4.1 The act

```text
look-up { collection, heading }        complete offer, no target; needs the Place the collection is kept at
```

- **Offers:** in the Place, one for each heading, worded "look up Rules in Town records". Elsewhere: none.
- **Refusals:** `TooFarAway` elsewhere; `Busy` during one's own look-up; `unknown-collection` and `unknown-heading`;
  `NoSupportedInteraction` with a target. All are worded.
- **Every Person may do it.** It is not an act of the person's own will in the sense of #892: a fallback may do it, and reports
  count that apart.
- **No quota.** The cost of looking is time.

### 4.2 The time it takes

`search_minutes`, then the reading time of the words that will be shown, at `reading_words_per_minute` (default 238, SK [R1]),
rounded up to a second, at least one second in all. A reference counts as one word. Integers only.

**What will be read is chosen at the start**, and its words are kept in the Process. The person takes the papers and reads them. A
version filed two minutes later is not in their hands. The end is then known from the first second, and a restart cannot change it.

### 4.3 What the reader perceives

| Fact | When | Heard by | Words |
| --- | --- | --- | --- |
| `look-up-began` | the act | the reader | I began to look up Rules in Town records. |
| `looked-up` {collection, heading, matched, shown} | the end | the reader | I looked up Rules in Town records: 7 entries, 5 read. |
| `entry-read` {entry, version, title, text, values, by, filed_at, earlier, state} | the same instant, one per entry | the reader | "*title*", filed {0}: "*text*" |
| `look-up-ended` {reason} | left the Place, or fell asleep | the reader | I left before I had read anything in Town records. |

- **Nothing there:** "I looked up Ballots in Town records: nothing is filed there."
- **Withdrawn:** `"title", withdrawn {0}. It said: "text"`.
- **Earlier versions:** " It has 2 earlier versions." is added when it fits.
- **The words always fit.** Of 280 bytes, the text may have 215 and the frame needs at most 30. The title gets the rest, at
  least 35, and only the title is shortened in the line. The fact always holds the whole title. The longest text KB-1 can file has
  212 bytes (§5.3).
- **It is a quotation.** The words stand in quotation marks under their title and date, never as a statement of the world.
- **`by`** is in the fact. It is not worded, because Organizations have no names until FR-3.
- **`looked-up` before `entry-read`**, all at one instant, so that whoever is prompted by it is prompted once (E-4). KB-1 adds no
  trigger to any Controller.

**Ending early.** `person-entered-place` for the reader, into another Place, and `fell-asleep` end the look-up with nothing read.
Speaking, eating and walking within the Place do not. Going out and coming back does not save it.

**What others see.** In the same Place, the reader carries the record `looking-up` {collection}. It names neither heading nor
results.

**How anybody learns of it.** The Place discloses `collections-here`, to whoever is there: the collections' titles and headings, and
when each was last added to. No entry title and no text. Nothing is said anywhere else, and no prompt mentions it (SK, Q-SK-5).

### 4.4 Memory

The archive implements `LessonProvider`: `entry-read` teaches **one row**, in the slot `archive.i-read`. Its key is the entry, its
value the title, its source `read`, held as an ordinary thing. The provider returns nothing else and no other pack may list
`entry-read`: a gate test in `systems/installed` refuses it. So what an entry says can never replace what somebody saw
(I-K3, I-K8). A look-up with five entries leaves five rows. MA-2a's section shows the newest that fit.

## 5. The three filers

### 5.1 `governance`

| Topic | From | Key | Title | Text |
| --- | --- | --- | --- | --- |
| `governance.provisions` | `governance-configured` (for the record), one filing per provision | `provision/<id>` | *its title* | "It is in force." / "It is not in force." |
| | `provision-enacted`, `provision-repealed` | same | same | "It is in force since {0}, enacted by ballot 1." / "It is not in force since {0}, repealed by ballot 2." Changed by the author's schedule, without a ballot (`ARC-385`), the sentence ends at the instant, as in `governance`'s own wording |
| `governance.ballots` | `ballot-opened` | `ballot/<number>` | "Ballot 1: *title*" | "It asks to enact it. Open until {0}." |
| | `ballot-closed` | same | same | "It asked to enact it. It passed, 3 for and 0 against." (or "failed", or "did not reach its quorum") |

`voted` is on no list. The proposer is left out, since no person is named. A provision without a title is printed by its id, as in
every other wording of `governance`.

**`governance-configured` holds more than may be told.** Besides titles, electorates, quorums and what is in force, it holds the
author's **schedule of future ballots and of changes without a ballot** (`ARC-385`), which nobody in the world has been told. The
filer reads only each provision's id, title and state. A scheduled ballot is on record from `ballot-opened` on, and a scheduled
change from `provision-enacted` or `provision-repealed` on; before that no entry, title or count hints at it (T-23).
`ballot-passed-over` and `scheduled-change-passed-over` are not filed: nothing about a rule changed. The kind is needed all the same: no Public fact says which provisions are in force when the world begins.

### 5.2 `economy`

Topic `economy.shop-hours`, from `shop-opened`. Key `hours/<place>/<operator>`. Title: "*Everyday Mart*: opening hours". Text:

| Hours | Text |
| --- | --- |
| one or more intervals | "It sells every day from 06:00 to 23:00." / "… from 09:00 to 12:00 and 14:00 to 18:00." |
| none written | "It sells at any hour." |
| closed all day | "It does not sell at any hour." |

**`Hours::words()` in `economy` is the only place that turns hours into words.** The door sign (FR-2) and #885's `hours-of` use it
too. Whoever lands first adds it. Eight intervals, the most allowed, fit in the limit.

### 5.3 `employment`: terms, stated for the record

**The switch.** A parameter `publish_terms`, default **false**, resolved for each employee like every parameter, so an author can
switch it on for one employer. It is separate from `show_effects` (#895). Its documentation says: "Anybody may read these terms.
Where a rule applies to a single employee, readers may recognise that person."

It may stand on a `while:` entry, and is then resolved **with the provision in force**, as `announce_topic` is for the notice. A
change of `publish_terms` alone changes no rule: it makes no group, and `complete` stays true. #895's table of what counts as a
change names every field, so C4 adds this row to it.

**The fact.** `terms-published`, system-internal and on the for-the-record list. One for each provision, employer and workplace:

| Field | Holds |
| --- | --- |
| `groups` | for each group whose clauses differ with and without the provision: its number, how many employees, whether a manager decides, and the terms |
| `gone` | the numbers of groups that no longer exist |
| `complete` | false when the provision also changes something there that no clause says, by #895's rule: the grace while there is no fine, the window, the warning thresholds, or how much a shift makes (`ARC-386`), which a ballot does not describe either |

Values, no words. It never lists the employees. Only employees with `publish_terms` count, for all three fields. **When the clauses
do not differ, there is no group**, and so no entry with terms.

**The number of a group** is its identity on the record, so an entry's earlier versions always speak of the same lead's group, even if
members come and go:
- New groups are numbered 1, 2, 3 … in the order of their lowest employee id. That employee is the group's *lead*.
- Later, a group keeps its number as long as its lead is in it, also when its terms or its size change.
- When two groups become one, the number of the lead with the lowest id stays, and the other is `gone`. When a group splits, the part
  with the lead keeps the number, and the other part gets a new one.
- A number is never used again. `employment` keeps the leads and the next number; neither is in the fact.

**When.** For every provision the section names, **in force or not**, so that it can be read before a vote. The core of #895 gives
the terms with and without the provision.

1. *At genesis* nobody is hired yet. So `employment` states `terms-due`, an internal fact without content. It is applied after all
   genesis facts, when everybody is hired, and the terms are then worked out.
2. *When a provision is applied or lifted*, all groups are worked out again, since one provision can change what another means.

`employment` keeps what it last published and states the fact again only when something in it changed. If hiring during a run is
added one day, its PR adds that occasion here.

**The filing.** Topic `employment.terms`. Key `terms/<provision>/<employer>/<workplace>/<number>`. Title: "*Fines for lateness*
at *The Daily Bean*", followed by " (2)" for group 2, and so on. A number in `gone` withdraws its entry. Text: "While it is in
force, for 2 employees: *clause*." The clause is #895's, unchanged. The longest text has 212 bytes, with a four-digit number of
employees.

**What the terms do not say.** When `complete` is false, there is one more entry, with key
`terms/<provision>/<employer>/<workplace>/other` and title "*Fines for lateness* at *The Daily Bean*: other rules". Text: "It also
changes rules for the staff that are not described here." Without any group it begins "It changes rules …". The terms' own text has
no room for this sentence. When `complete` becomes true again, the entry is withdrawn.

**The notice to the staff stays as it is.** It still goes to exactly the people it binds, and is never filed. `notices` has no filer,
so no text by a person can be filed either (I-K9).

## 6. Configuration

```yaml
# configure/archive.yaml
collections:
  town-records:
    title: Town records               # 1 … 40 bytes
    kept_at: [cafe]                   # 1 … 8 Places
    search_minutes: 2                 # 0 … 60. An assumption, not a cited value
    reading_words_per_minute: 238     # 50 … 1000. Silent reading of English prose by adults, Brysbaert 2019 (SK [R1])
    results: 5                        # 1 … 10 entries read in one look-up
    keep_entries: 1000                # 1 … 5000 per heading
    keep_versions: 8                  # 1 … 8 of one entry, the current one included. An assumption
    headings:                         # 1 … 8, in the order they are offered
      rules:   { title: Rules,         files: [governance.provisions, employment.terms] }
      ballots: { title: Ballots,       files: [governance.ballots] }
      hours:   { title: Opening hours, files: [economy.shop-hours] }
```

Refused when the world is loaded, by name: an unknown topic (with the nearest known one); a topic whose pack the world does not
enable; an unknown Place; the same topic twice in one collection; a heading that files nothing; two collections with one title at
one Place; a value out of its bounds; more than 16 collections.

`employment.terms` listed while no employer has `publish_terms` is allowed. The heading then holds no terms.

### 6.1 Generic, nothing hardcoded

| What a world may want different | Where it is said |
| --- | --- |
| which records exist, their names, headings and what each heading lists | `configure/archive.yaml` |
| where they are kept, in one Place or several | `kept_at` |
| how long searching and reading take, how much one look-up shows, how much is kept | `search_minutes`, `reading_words_per_minute`, `results`, `keep_entries`, `keep_versions`; each has a unit, bounds and a default, and its source or "an assumption" stands beside the default |
| whose terms are public | `publish_terms`, in `employment`'s own section |

- **The archive names no pack, topic, world, Place or person in its code.** It knows only the trait of §3.2. A new pack becomes readable
  by adding its own `Filer` and one topic to a file. Three packs use the trait from the start, so it is no abstraction in advance.
- **What stays a constant, and why:** 280 bytes for a wording and 64 for a title are wire formats, and 215 follows from them (§4.3).
  64 entries on a page is storage: no Person can tell. The upper bounds of §6 protect the cost check of §8.
- **"Rules", "The Daily Bean", the café and all other names in this document are examples** from one world's files.
- **Proof:** T-27, on a world that is none of the shipped ones.

## 7. Saves and compatibility (B2)

| World | Effect of this PR |
| --- | --- |
| Without `archive`, `employment` and `recollection` | none: facts, digests, observations and prompts are byte-identical, and older saves resume |
| **With `employment`, without `archive`: the exception to I-K7** | `publish_terms` becomes part of employment's configuration fact, and `terms-due` and `terms-published` of its declaration. **So that fact and the digests change, and saves from before are refused by name.** With `publish_terms` off neither fact is stated, and every other fact, observation and prompt is the same |
| **With `recollection`, without `archive`** (correction of 2026-12-30, found in review) | its declaration gains `entry-read`, because it lists what every provider of the build teaches from (`ARC-405`). **So its composition digest changes, and saves from before are refused by name.** Its facts are the same. No shipped world has it |
| With `archive` | new. From then on, adding a filer or a kind refuses that world's older saves (K-1) |

- Because of the exception, KB-1 lands in the one save window, together with the other approved changes that refuse older saves, so
  that there is one break. It never lands alone, and never between the arms of a study.
- No save format number changes: new Processes and facts use the existing form.
- The declared kinds come from the build's catalog, so the refusal in the last row also comes when a build gains a filer that the
  world does not use.

## 8. Test ownership

| Layer | Owns |
| --- | --- |
| Unit | shortening of titles, reading time, `Hours::words()`, page order and moving, diffs of published groups |
| Integration (composed worlds) | who perceives what, visibility, filing, look-up, ending early, restart, replay |
| Real binary, no model | the acceptance of §10 |
| Gate 1 (real language model) | **not required.** No prompt text, trigger or tool changes, and KB-1 claims nothing about behaviour |
| Gate 2 (real lifecycle) | kill and resume in the middle of a look-up, with the real binary |
| CI | impact selection. `systems/installed` and the generated reference change, so the selection will be wide |

| # | Test | Mutant it must catch |
| --- | --- | --- |
| T-1 | **B1:** a test filer lists `notice-requested` in `kinds` only, and returns a filing: nothing is filed, and it was not asked | every system-internal fact accepted |
| T-2 | A test filer lists a kind stated once `Public` and once to named people: only the first is filed | the visibility check removed |
| T-3 | A filer is not asked about another pack's fact of a kind it lists | the check of who stated it removed |
| T-4 | A filing that names a person is refused by name; no person's name stands in any entry of the acceptance run | names of any entity printed |
| T-5 | Two groups with different terms: each group's notice stays its own; the records show both, each with its group; no audience list appears in any archive fact | the filer reads the notice |
| T-6 | `publish_terms` off: neither fact is stated, and no terms are found. On for one of two employers: only that one's | the parameter ignored |
| T-7 | Terms of a provision not in force can be read before the ballot closes, and equal the clause the notice then uses | terms published only on `provision-applied` |
| T-8 | Genesis: the terms count everybody hired, and titles hold names, with `archive` listed first and listed last | terms worked out at configuration; names printed when the filing is made |
| T-9 | **B2:** a world with `employment` and no archive, before and after: only employment's configuration fact and the digests differ; an old save is refused by name. Without employment: byte-identical, and the old save resumes | `terms-due` stated with the switch off |
| T-10 | Another person in the Place perceives neither results nor heading; somebody elsewhere sees no offer and no collection | `entry-read` stated to the Place |
| T-11 | `collections-here` holds no entry title and no text | titles added to it |
| T-12 | Leaving and returning before the end reads nothing; walking within the Place reads all | only the end's Place compared |
| T-13 | A version filed during the look-up is not read; the next look-up reads it | the entries fetched at the end |
| T-14 | An entry changed after 64 others is found first; equal instants: the higher number first | the entry left on its old page |
| T-15 | The reading time of a hand-counted text, as a number, at 238 words a minute and at another speed | the search time alone; 238 written into the code |
| T-16 | The longest text of every filer, and a 64-byte title: the line has at most 280 bytes and every number | the end of the line cut |
| T-17 | A title of 80 bytes and a name of 64: the encoded title has at most 64, the fixed words are whole, and a Chinese name is not cut inside a character | the end of the title cut |
| T-18 | **Memory:** an entry with a false opening hour leaves `hours-of` as the person saw it, and one `i-read` row | `entry-read` teaches `hours-of` |
| T-19 | A player posts a notice with an unusual word: no entry holds it | `notices` given a filer |
| T-20 | Removing the archive changes no other pack's facts (I-K3) | — |
| T-21 | The same look-up by `rule`, by a scripted language-model seat and by an outside agent gives the same facts | — |
| T-22 | A save with a look-up under way, resumed: the same facts at the same instants, byte for byte, on three platforms | — |
| T-23 | **A scheduled ballot stays unknown:** one is scheduled for the next day. Until it opens, no entry, title, count or `collections-here` differs from the same world without it; from then on it is on record. The same for a change scheduled without a ballot, whose text then names no ballot | the filer files the schedule; "enacted by ballot" without one |
| T-24 | **What is not described:** a provision that also changes `warning_at` gives the terms and the "other rules" entry; one that changes only `warning_at`, or only how much a shift makes, gives that entry alone, without "also"; one that changes only an amount while there is no fine, or only `publish_terms`, gives neither | `complete` ignored; a terms entry for equal clauses |
| T-25 | **Group numbers:** after further provisions two groups swap order by size, then merge, then split: each entry's versions speak of the same lead throughout, and a number that is gone never returns | groups numbered by size; a free number used again |
| T-26 | A pack states the same position twice: one version. A withdrawal of something never filed: no entry. Withdrawn twice: one withdrawal, which still shows the last title, text and values | every filing stored; the text lost at a withdrawal |

| T-27 | **Generic:** a small world written for this test, with none of the shipped worlds' names: two collections, one of them kept at two Places, other headings, a test pack's own topic, `reading_words_per_minute` 100, `results` 2, `keep_versions` 2. A look-up in either Place gives the same texts, after the time worked out by hand | any of these values, or any pack's topic, written into the archive's code |

T-1 to T-3 and T-27 need filers of their own. The catalog is written once per process, so they live in their own test binary, as
`relationships/tests/curve_catalog.rs` does. Expected texts and times are written by hand in the tests.

**Cost check:** 5,000 entries under one heading, each with 8 versions, measured twice: with full pages, and after so many new
versions that most old pages hold one entry. A look-up takes at most 5 ms and a filing at most 20 ms on the slowest CI machine.
The filing's limit is new and is a guess to be measured in C1. If either fails, stop and report.

## 9. Departures from the direction

Two of these change a **frozen technical line** of the direction, and need approval together with KB-1's freeze. They come first.

| SK | Here | Why |
| --- | --- | --- |
| **§2.1 (frozen): a text has at most 200 bytes** | **215 for texts filed by a pack.** Entries written by people keep 200 (KB-4) | The longest clause of #895 makes a text of 212 |
| **§3.1 (frozen): `terms-published` is KB-1's only for-the-record kind** | **`governance-configured` is a second one** | Nothing Public says which provisions are in force at the start. Its schedule of ballots is never filed (§5.1, T-23) |
| §2.1, §4.2: the reader sees who filed it ("by an employer") | In the fact as `by`, not in the words | Organizations have no names until FR-3, and the title already names the workplace |
| §3.1: `file` returns at most one filing | A list | `governance-configured` holds all provisions |
| §3.1: refuse a world that lists `archive` late | Any order works (§3.3) | Better for authors, and it needs no check |
| §3.1: names stand in the text | In the title only (§3.4) | A name can then never push out a number |
| §4.1: dying ends a look-up | Left out | No pack states a death today. The PR that adds one adds this |
| §6.1: `entry-withdrawn` is a fact of its own | A state of `entry-filed` | One way in, one rule for versions |
| §6.3: a title over the limit is refused | A pack's title is shortened (§3.4) | An author's long provision title would stop the world. For people's own titles KB-4 keeps the refusal |
| §7: `keeper`, `readers`, `writers`, `filed_after`, `show_withdrawn` | Left out | Nothing in KB-1 uses them. Each is added by the PR that needs it |
| §6.2: `keep` 5,000 entries by default, and by days | 1,000 by default, 5,000 at most, no days | A town's records number in the hundreds |
| #895 §3.3: one public sentence with provision, place and terms | Provision and place in the title, terms in the text; the clause is unchanged | Names are printed only in titles |

**Limits to know**
- Without words to search for, a look-up reads the newest `results` entries of a heading. Older ones cannot be reached until KB-2. A
  town with more than five ballots will notice this.
- Reading time counts words at spaces. A line in a language written without them, such as Chinese, counts as one word and is read too fast.
- Terms that hold **without any provision** are not recorded. An employer that has always fined lateness has no entry.

## 10. Acceptance

One run with the real binary and no model: Market Town with `governance`, `notices` and `archive`, one provision, one ballot, two
employers of which one publishes its terms, and scripted seats, for two world days.

- [ ] Every line of §1 is observed, with the texts written in the test.
- [ ] The employer that does not publish its terms appears in no entry.
- [ ] Killed and resumed in the middle of a look-up, and between a ballot's close and the next look-up: the same history.
- [ ] Replayed from the log: the same entries, byte for byte.
- [ ] A new person who enters after the ballot reads its result.
- [ ] Nobody outside the café is offered `look-up`.

**The boxes stay open until PR 2 has made this run.** What PR 1 shows of each line, in smaller worlds:

| Line | Shown by PR 1 | Not shown yet |
| --- | --- | --- |
| §1 | the texts of rules, ballots and hours, and their new versions (`town.rs`); the memory of what was read (`town.rs`) | Market Town, and everything about terms |
| Employers | nothing | all of it |
| Killed and resumed | in the middle of a look-up, with the real binary (`look_up.rs`) | between a ballot's close and the next look-up |
| Replayed | a day of `rule` and a client's look-ups, with the real binary (`look_up.rs`) | the same with terms |
| A new person | nothing | all of it |
| Outside the Place | no offer, and a refusal by name (`lookup.rs`) | the same in Market Town |

## 11. Commits

Every commit: `[ ]` implementation · `[ ]` validation · `[ ]` logic review. Evidence is recorded here as it is made.

### C1. Filing (`systems/archive`, `systems/archive/filing`)
- **Goal.** Facts become entries. Nobody can read them yet.
- **Scope.** The filing crate; configuration; `archive-configured` and `entry-filed`; pages; printed names; the installed line,
  catalog line and gates; `ARC-410`, `ARC-411`, `DEP-180`. No act, and no edit to another pack.
- **Validation.** T-1 to T-4, T-14, T-17, T-26, T-27's filing half; every refusal of §6 by name; the filing part of the cost check.
- **Accepted when** a test filer's facts are found in the Processes after a restart, and nothing is filed from a fact that §3.2
  excludes.
- **Failure cases.** Catalog not registered: panic by name. Configuration missing: refused by name. A filing against the rules:
  refused, naming the pack and the rule.

### C2. Looking up
- **Goal.** A Person can read entries, with the outcome of §4.
- **Scope.** The act, offers, refusals, `looking-up`, the four facts, both records, all wordings and their samples.
- **Validation.** T-10 to T-13, T-15, T-16, T-20, T-22, T-27; the look-up part of the cost check.
- **Accepted when** the three ways of ending (read, left, asleep) each give exactly the facts of §4.3.
- **Failure cases.** The Place's collection is empty: a normal answer. The reader no longer exists at the end: nothing is stated.

### C3. Governance's and economy's filers
- **Goal.** Rules, ballots and hours are in the records.
- **Scope.** One `Filer` in each pack; `Hours::words()`. No fact, payload or declaration of either pack changes.
- **Validation.** Every row of §§5.1 and 5.2 as exact text; T-8 for names; T-23; saves of worlds without the archive still resume.
- **Accepted when** the diff shows no change to either pack's declaration.

### C4. Employment's terms
- **Goal.** Staff terms are public where the author says so.
- **Scope.** `publish_terms`, `terms-due`, `terms-published`, the kept state, the filer. The notice is not touched.
- **Validation.** T-5 to T-9, T-19, T-24 and T-25. The notice's recorded texts are unchanged.
- **Accepted when** T-9 shows exactly the exception of §7 and nothing more.
- **Failure cases.** A section that names no `while:`: no `terms-due`. A world without `governance`: the same.

### C5. Memory, reference and the whole run
- **Goal.** One row per entry read, and the acceptance of §10.
- **Scope.** The `LessonProvider` and its gate; `docs/MODULE_SPEC.md`, the generated reference, the pack's `README.md`; the
  acceptance test. **No change under `cognition/`.** If one is needed, stop and report.
- **Validation.** T-18, T-21, §10, and the mutants of the whole table on the final head.

### Evidence (kept current)

| Commit | Implementation | Validation | Logic review |
| --- | --- | --- | --- |
| C1 | [x] | [x] `systems/archive/tests/filing.rs`, `section.rs`, `cost.rs`: PASS. Filing costs 4.3 ms (limit 20) | [x] by its author; the independent review is the PR's |
| C2 | [x] | [x] `lookup.rs`: PASS. A look-up costs 0.26 ms (limit 5). T-22 in one process there, and with a killed server in `tools/cli/tests/look_up.rs`, on Linux, Windows and macOS | [x] as above |
| C3 | [x] | [x] `town.rs`, `systems/installed/tests/filers.rs`: PASS | [x] as above |
| C4 | [ ] waits for the change of `Employment` that `employment` version 5 begins with | [ ] | [ ] |
| C5 | [ ] memory, reference and specification are done; the run of §10 needs C4 | [ ] T-18 PASS; T-21 PASS on Linux, Windows and macOS; §10 not run | [ ] |

27 planted mistakes, the mutants of §8 that C1 to C3 own and three more, are each caught by a named test. They run again on the final head.
`rule` looks things up by itself, because it takes complete offers it does not know: 43 times in a day of two residents in one room. That is
noise, as the direction says, and reports count it apart.

**Deviation: two PRs instead of one (decided by the coordinator, 2026-12-30).** Scope, invariants and acceptance stay as frozen.
- **The numbers.** Estimated: 1,300 lines of code for everything. Real: about 2,280 without comments for C1 and C2 alone. The estimate
  left out most of the refusals of the configuration, the paged shelf with its versions, and one wording for each fact, offer and
  refusal.
- **PR 1** has C1, C2, C3 and C5's memory, reference and specification. The rule below would only take the shop hours out, about 100
  lines, and the review would stay as large, so they stay in.
- **PR 2** has C4 and the run of §10. It needs the change of the `Employment` component that `employment` version 5 begins with.
- PR 1 lands before the save window only if it moves no baseline and no save. That is shown by a run, not argued.

**Bounded corrections, inside the frozen contract**
- A filing's statement is either current or withdrawn: one enum (`Filed`) instead of a flag beside optional fields.
- A title part may be words the author wrote (`TitlePart::Quoted`), so that shortening never touches the fixed words.
- `looking-up` is a component beside the Process, so that whether somebody is busy is read without searching the Processes.
- The memory row's key is the collection, the heading and the entry's number, since numbers are given within a heading.
- Leaving is judged by `person-entered-place` alone. Presence states it for another Place only, so a second look at the Place was dead code.

**Size:** about 1,300 lines of code and 1,600 of tests. If C1 and C2 alone pass 1,300, C3's hours move to a follow-up, as SK §12
allows.

## 12. Boundaries and stop conditions

**Both spatial gates** (`ENGINEERING_RULES.md` §22): a 3D client needs only the Place, and both clients get offers, times and results
from the server. Nothing is matched or ranked in a client.

**Reuse.** No library is added. KB-1 orders by time only. `DEP-180` records why no search engine is adopted, and KB-2 reopens it.

**Emergence** (§23): the act, the Place and the time are declared world rules. The result is perceivable information. There is no
trigger, no reminder and no prompt line. If nobody uses it, that is a finding.

**Stop and report if:** the kernel needs more than K-1; a contract, a prompt or a Controller must change; another System needs to
read an entry; a filer needs a fact that is neither Public nor on the list; T-9 shows any other difference; or the cost check fails.

## 13. Approval and execution contract

**Approved:** the design, with the first two rows of §9 (operator, 2026-12-29, item 15), under the condition of §6.1.

| | |
| --- | --- |
| One PR | from `main`, in a fresh worktree and a fresh session, with the commits C1 to C5 of §11. **Two PRs since 2026-12-30:** §11, *Deviation* |
| Paths | §11. Nothing under `cognition/`, `clients/`, `kernel/` or `contracts/` |
| Tests | §8, with every mutant of the table on the final head; the whole controller suite and the Rust core once on the final head |
| Spending | no paid calls |
| Builds | one heavy build at a time on a shared machine; long runs hosted |
| Merge | in the save window of §7, after an independent review with its own paragraph on §6.1 |
| Stops | §12 |
