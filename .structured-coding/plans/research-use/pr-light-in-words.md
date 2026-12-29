# PR design: a person reads how light it is outside (LW)

**Lifecycle:** `DRAFT`. Not approved. It changes every page a model reads in a world with a calendar, so the operator decides.
It is built only after the running paid comparison has been counted.
**Requested by:** #1167.
**Audit base:** `origin/main @ ae81da691`.
**Binding:** `ENGINEERING_RULES.md` §23 (E-1 … E-9); `ARC-396` (the owner words its own), `ARC-400` (a worded entry in a disclosed
record), `ARC-270` (how the 3D client draws the light).
**Proposed record:** one new `ARC` record, numbered at the freeze.

## 1. Outcome

Today a person run by a model reads:

> Now: 22:00

With this design they read:

> Now: 22:00. It is dark outside.

It is a fact beside the time. It is no memory, raises no thought and says nothing about what to do.

**Not in scope:** how light a room is; lamps and windows; rules that depend on light (seeing less far, sleeping worse, shops
closing); the weather on the page; the date on the page.

## 2. What the world knows today

| | Today | Where |
| --- | --- | --- |
| The light of the sky | Known: `day`, `civil-twilight`, `astronomical-twilight` or `night`, from the sun's height at the world's date and position | `systems/calendar/src/sun.rs` `phase_at` |
| Who is told | Everybody, about the place they are in, indoors and outdoors alike (`calendar-light`) | `systems/calendar/src/system.rs` `discloses` |
| Dawn or dusk | Not in that record. The day's own times (`calendar-day`, `events`) are disclosed beside it and settle it | `systems/calendar/src/day.rs` `DayEvents` |
| Indoors or outdoors | **Not known.** `outdoor` is a free tag that `bodies` reads for how many people fit. High Street in Market Town and Social Café does not carry it, Lakeside's lane does. A missing tag does not mean indoors | `systems/bodies/src/occupancy.rs`; `worlds/*/places/` |
| Lamps, windows | **Not known.** Lamps are parts of the 3D picture, and no System reads them. A lamp post is a furnishing with a shape and no light | `MODULE_SPEC.md`, the depiction file's `interior`; `CORE_CONCEPTS.md` §6.5 |

Who uses the record today:

| Reader | Uses |
| --- | --- |
| 3D client | the phase, for the sky's brightness, and the sun's place for the key light |
| 2D client | the sun's place, from `calendar-day` |
| Client for outside agents | the phase, as `calendar.light` (`night`) |
| Model controller | **nothing** |

On two recordings from before 2026-12-28, no page said how light it was. 107 of the 335 decisions of the one-day recording were
made while it was not day: 57 in the café, 34 in the shop, 11 in the park, 5 elsewhere.

## 3. Decisions

### 3.1 Which light: the sky's, said as "outside"

The line states the light of the sky, and always says "outside". It is then true in the street, in the park and in a lit shop.

A light of the place itself (a lit café, a dark flat, a street under lamps) would need three facts that nobody states: whether a
place has a roof, whether it has windows, and whether its lamps are on. Guessing them from a tag would be wrong on High Street.
So a room's light is a later design of its own: a System Pack that owns lamps and their switches, with acts to turn them on and
off. This line stays true when that pack exists.

**Limit.** Somebody in a room without a window is told too. The world discloses the record to them today, and the rule does not
change here. A person who sleeps perceives nothing and gets no page.

### 3.2 One fact for everybody, worded by its owner

`calendar` adds an optional `words` (a `Wording`, `ARC-396`) to the `calendar-light` record it discloses, as `relationships` does for a
tie (`ARC-400`). The stored state does not change.

- The model controller prints `words` behind the time and knows no phase.
- The client for outside agents shows the same words beside `calendar.light`, which stays.
- The 2D and the 3D client draw the light and need no words. They ignore the new field.

*Rejected:* the controller words the phase itself. Two readers would then have two sentences for one fact, and `ARC-396` gives the
words to the owner.

### 3.3 The words

| Phase | Before the sun's highest point | After it | Characters on the page |
| --- | --- | --- | --- |
| `day` | It is light outside. | It is light outside. | 22 |
| `civil-twilight` | It is getting light outside. | It is getting dark outside. | 30 / 29 |
| `astronomical-twilight` | It is almost dark outside. | It is almost dark outside. | 28 |
| `night` | It is dark outside. | It is dark outside. | 21 |

- The characters include the full stop and the space that join the line to the time.
- `civil-twilight` on a day without a highest point in its record has no direction and reads "It is half light outside."
- `astronomical-twilight` runs from 6 to 18 degrees below the horizon. For most of it people need lamps, so it is "almost dark"
  in the morning too.
- The line speaks of light only, never of the sun, so it is also true under clouds.

### 3.4 Where it stands

On the time's own line in `MY DAY`. A page without `MY DAY`, or a world without a calendar, stays as it is.

### 3.5 No thought, no advice

- It adds no consult. A person thinks for the same reasons at the same moments as before: the line is read when they think
  anyway. `daylight-changed` stays without words (#1087), so `notice_told` cannot raise a thought from it either.
- By §23.2 it is class (b), perceivable information. E-9 names daylight as a way to know the time of day, and calls it a patch to
  fire a behaviour from it. Nothing here does.
- By E-5 it describes. A sentence such as "It is dark, time to go home" is excluded.
- By E-3 and E-8 every kind of controller gets the same record.

What people do in the dark may change, because they now know it is dark. That is the purpose. It is not measured here.

### 3.6 A switch, off at first

`[controller] light_told`, default `false`, stated in a run's manifest like `notice_told`. With it off, every page is byte for byte
what it was. The next comparison turns it on for all its arms or for none.

*The alternative* is no switch: one path less to keep, but every run after the merge then differs from every run before it.

## 4. Cost

| | Characters |
| --- | --- |
| Longest line | 30 |
| Mean over the 335 decisions of the one-day recording | about 22 |
| Mean page of that recording | 6,144 |
| Share | about 0.4 % |

It costs no extra call. The disclosed record grows by about 60 bytes in every observation of a world with a calendar, switch or no
switch.

## 5. What moves

| | Moves? |
| --- | --- |
| Saves | No. No stored form, no `declaration()` line, no version and no schema number changes. The build proves it by opening an older save |
| The 30-day baselines, which hold facts | No: no fact changes |
| Recorded model calls that tests replay | No, with the switch off |
| Decision logs | An older log reads as before; the situation gets one field that is left out when empty |
| `wordings.fingerprint` | No: it lists the words of facts, and this is a record. The six sentences get a test of their own |
| Recorded observations (`tests/fixtures/observations`, `clients/agent/tests/fixtures`) | They stay as they are, because the field is optional. The next recording holds it |
| Comparisons between runs | A run with the switch on is not comparable, page for page, with one without |

## 6. Building it

One pull request, about three commits, after the freeze:

1. `calendar`: the words and the optional field. Tests: a real world stepped through one day reads each sentence at its hour, morning
   and evening apart; a day without twilight; an older save opens.
2. The model controller: the switch, the field in the situation, the line. Tests: with the switch off a page is byte for byte the
   same; with it on, only that line differs; a day played by a scripted model has the same number of consults with the switch on
   and off.
3. The client for outside agents shows the words, and the specifications follow.

**Acceptance.** In one real run of a day, free of charge, every page's line agrees with the phase the record held at that instant.
Planted faults that must be caught: morning and evening swapped; the line printed with the switch off; the words taken from the
day before.

## 7. For the operator

| | Question | Recommendation |
| --- | --- | --- |
| Q1 | Should people read how light it is outside, beside the time? | Yes |
| Q2 | Is it enough to say it of the sky, and to leave lamps and dark rooms to a later design? | Yes: the world knows neither today |
| Q3 | Off at first, and switched on for a whole comparison? | Yes |
