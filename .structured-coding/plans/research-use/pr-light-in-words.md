# PR design: a person reads how light it is outside, and the weather (LW)

**Lifecycle:** `DRAFT` r2 (red team's findings on r1 worked in; the weather of #1093 added). Not approved. It changes every page a model reads in a world with a calendar, so the operator decides.
It is built only after the running paid comparison has been counted and #1087 is merged, whose words for the weather it takes over.
**Requested by:** #1167 (the light) and #1093 (nobody learns that the fog has lifted).
**Audit base:** `origin/main @ ae81da691`.
**Binding:** `ENGINEERING_RULES.md` §23 (E-1 … E-9); `ARC-396` (the owner words its own), `ARC-400` (a worded entry in a disclosed
record), `ARC-68` (the weather), `ARC-270` (how the 3D client draws the light).
**Proposed record:** one new `ARC` record, numbered at the freeze.

## 1. Outcome

Today a person run by a model reads:

> Now: 07:00

With this design they read, on a foggy morning and three hours later:

> Now: 07:00. It is light outside. It is foggy.
>
> Now: 10:00. It is light outside. The sky is clear.

The sentences are facts beside the time. They are no memory, raise no thought and say nothing about what to do.

**Why light and weather are one design.** Both are what a person sees when they look outside, both have the same readers, the same
place on the page and the same switch. Only the owner differs, so each has a sentence of its own (§3.2).

**Not in scope:** how light a room is; lamps and windows; rules that depend on light or weather (seeing less far, sleeping worse,
shops closing); temperature and wind; the date on the page.

## 2. What the world knows today

| | Today | Where |
| --- | --- | --- |
| The light of the sky | Known: `day`, `civil-twilight`, `astronomical-twilight` or `night`, from the sun's height at the world's date and position | `systems/calendar/src/sun.rs` `phase_at` |
| Who is told | Everybody, about the place they are in, indoors and outdoors alike (`calendar-light`) | `systems/calendar/src/system.rs` `discloses` |
| Whether it is getting lighter or darker | Not in that record. The day's record holds the sun's height every 15 minutes, which settles it | `systems/calendar/src/day.rs` `CalendarDay::track` |
| The weather | Known for each hour: clear, partly cloudy, overcast, fog, drizzle, rain, heavy rain or thunderstorm. Told like the light, as `weather-now` | `systems/weather/src/system.rs` `discloses` |
| Indoors or outdoors | **Not known.** `outdoor` is a free tag that `bodies` reads for how many people fit. High Street in Market Town and Social Café does not carry it, Lakeside's lane does. A missing tag does not mean indoors | `systems/bodies/src/occupancy.rs`; `worlds/*/places/` |
| Lamps, windows | **Not known.** Lamps are parts of the 3D picture, and no System reads them. A lamp post is a furnishing with a shape and no light | `MODULE_SPEC.md`, the depiction file's `interior`; `CORE_CONCEPTS.md` §6.5 |

**Which worlds.** Market Town and Social Café have a calendar; only Market Town has weather. Lakeside and the bodies yard have
neither, so nobody there reads either sentence.

Who uses the two records today:

| Reader | Uses |
| --- | --- |
| 3D client | the light's phase, for the sky's brightness, and the sun's place for the key light |
| 2D client | the sun's place, from `calendar-day` |
| Both clients, the weather | **nothing**: neither draws fog, rain or cloud |
| Client for outside agents | the light as `calendar.light` (`night`) and the weather as `weather` |
| Model controller | **nothing** |

On two recordings from before 2026-12-28, no page said how light it was. 107 of the 335 decisions of the one-day recording were
made while it was not day: 57 in the café, 34 in the shop, 11 in the park, 5 elsewhere. It was foggy from 07:00 to 10:00 that
day. Memory says so with #1087 ("It was foggy."), and nothing ever says that it was over.

## 3. Decisions

### 3.1 Which light: the sky's, said as "outside"

The line states the light of the sky, and always says "outside". It is then true in the street, in the park and in a lit shop.

A light of the place itself (a lit café, a dark flat, a street under lamps) would need three facts that nobody states: whether a
place has a roof, whether it has windows, and whether its lamps are on. Guessing them from a tag would be wrong on High Street.
So a room's light is a later design of its own: a System Pack that owns lamps and their switches, with acts to turn them on and
off. This line stays true when that pack exists.

**Limit.** Somebody in a room without a window is told too, and so would be somebody underground, if a world had such a
place. The world discloses both records, the light and the weather, to them
today, and the rule does not change here. A person who sleeps perceives nothing and gets no page.

### 3.2 The same facts for everybody, each worded by its owner

`calendar` adds an optional `words` (a `Wording`, `ARC-396`) to the `calendar-light` record it discloses, and `weather` adds one to
`weather-now`, as `relationships` does for a tie (`ARC-400`). The stored states do not change.

- The model controller prints the sentences behind the time, the light first. It knows no phase and no kind of weather.
- The client for outside agents shows the same words beside the values it shows today, which stay.
- The 2D and the 3D client draw the light, so they need no words for it. They ignore the new fields.
- **A human player does not learn the weather today, and will not by this pull request.** Neither client reads `weather-now`. With
  the switch on, a person run by a model knows that it is raining, and a human player in the same street does not. #1179 plans the
  client side: a word beside the player's clock ("Rain"), and clouds, fog and rain in the picture. The word is decided here, in Q1.

**These are two public records with a new field, and outside agents receive it whether the switch of §3.6 is on or off.**

*Rejected:*

- *One joined sentence, "It is dark and foggy outside."* One pack would have to word the other's fact. `calendar` does not know that
  weather exists, and a world may have a calendar and no weather. "It is dark outside. It is foggy." says the same.
- *The controller words both itself.* Two readers would then have two sentences for one fact, and `ARC-396` gives the words to the
  owner.

### 3.3 The words

**The light**

| Phase | The sun is rising | The sun is sinking | Characters on the page |
| --- | --- | --- | --- |
| `day` | It is light outside. | It is light outside. | 22 |
| `civil-twilight` | It is getting light outside. | It is getting dark outside. | 30 / 29 |
| `astronomical-twilight` | It is still mostly dark outside. | It is almost dark outside. | 34 / 28 |
| `night` | It is dark outside. | It is dark outside. | 21 |

- The characters include the full stop after the time and the space before the sentence. A sentence of weather adds one space.
- **Rising or sinking** is read from the day record's `track`: the sample at or before now against the next one. An equal pair counts
  as rising. The time of day is no substitute. In Reykjavik in June the sun is lowest at about 01:30 on the clock, and at 01:00 it
  is still getting darker.
- `astronomical-twilight` runs from 6 to 18 degrees below the horizon. For most of it people need lamps, hence "mostly dark".
- The sentence never speaks of the sun, so it is also true under clouds, and in a polar day or night.

**The weather**, in the words #1087 gives to memory, said of now:

| Condition | Memory (#1087) | The page | Characters |
| --- | --- | --- | --- |
| `clear` | nothing | The sky is clear. | 18 |
| `partly-cloudy` | nothing | It is partly cloudy. | 21 |
| `overcast` | nothing | It is overcast. | 16 |
| `fog` | It was foggy. | It is foggy. | 13 |
| `drizzle` | It was drizzling. | It is drizzling. | 17 |
| `rain` | It was raining. | It is raining. | 15 |
| `heavy-rain` | It was raining hard. | It is raining hard. | 20 |
| `thunderstorm` | There was a thunderstorm. | There is a thunderstorm. | 25 |

A dry sky has words here and none in memory. On the page it is what a person sees now; without it, no sentence could mean "dry" or
"nobody told me". In memory it would be a line for every dry morning.

**This is the answer to #1093.** Memory goes on saying that there was fog, and the page says that the sky is clear. Memory gets no
line "The fog lifted." Such a line would be possible without changing the fact, because the pack's own record of the day holds the
hour before. But it would be remembered by people who were indoors or asleep, and it would say again what the page says.

### 3.4 Where it stands

On the time's own line in `MY DAY`. The sentences belong to the time. They are not lines of memory, so they carry no citation, and
`ARC-400` item 6, which lets only a tie stand uncited in memory, is not touched.

**Nothing is kept.** The sentences are read from the observation the page is made from. A person who is in no place gets neither
record, and then the line is the bare time, never the last sentence seen. A page without `MY DAY`, or a world without the records,
stays as it is.

### 3.5 No thought, no advice

- It adds no consult. A person thinks for the same reasons at the same moments as before: the line is read when they think
  anyway. `daylight-changed` stays without words, and `weather-changed` stays left out of `notice_told` (#1087).
- By §23.2 it is class (b), perceivable information. E-9 names daylight as a way to know the time of day, and calls it a patch to
  fire a behaviour from it. Nothing here does.
- By E-5 it describes. A sentence such as "It is raining, take an umbrella" is excluded.
- By E-3 and E-8 every kind of controller gets the same record.

What people do in the dark or the rain may change, because they now know of it. That is the purpose. It is not measured here.

### 3.6 A switch, off at first

`[controller] outside_told`, for both sentences together, default `false`, stated in a run's manifest like `notice_told`. With it
off, every page is byte for byte what it was. The next comparison turns it on for all its arms or for none.

*The alternative* is no switch: one path less to keep, but every run after the merge then differs from every run before it.

## 4. Cost

| | Characters |
| --- | --- |
| Longest line | 34 + 25 = 59 |
| The light, mean over the 335 decisions of the one-day recording | about 22 |
| The weather, mean over the same decisions | about 17 |
| Mean page of that recording | 6,144 |
| Share | about 0.6 %; 0.4 % in a world without weather |

It costs no extra call. The two disclosed records grow by about 60 bytes each in every observation, switch or no switch.

## 5. What moves

| | Moves? |
| --- | --- |
| Saves | No. No stored form, no `declaration()` line, no version and no schema number changes. The build proves it by opening an older save |
| The 30-day baselines, which hold facts | No: no fact changes |
| Recorded model calls that tests replay | No, with the switch off |
| Decision logs | An older log reads as before; the situation gets two fields that are left out when empty |
| `wordings.fingerprint` | No: it lists the words of facts, and these are records. The 14 sentences get a test of their own |
| Recorded observations (`tests/fixtures/observations`, `clients/agent/tests/fixtures`) | They stay as they are, because the fields are optional. The next recording holds them |
| Comparisons between runs | A run with the switch on is not comparable, page for page, with one without |

## 6. Building it

One pull request, about three commits, after the freeze:

1. `calendar` and `weather`: the words and the optional fields. Tests: a real world stepped through one day reads each sentence at its
   hour, morning and evening apart; Reykjavik on 24 June still gets darker at 01:00 and gets lighter at 02:30; the fog of a recorded
   morning lifts; an older save opens.
2. The model controller: the switch, the fields in the situation, the line. Tests: with the switch off a page is byte for byte the
   same; with it on, only that line differs; a person in no place reads the bare time, also right after a page that had a sentence; a
   day played by a scripted model has the same number of consults with the switch on and off.
3. The client for outside agents shows the words, and the specifications follow.

**Acceptance.** In one real run of a day, free of charge, every page's line agrees with the light and the weather the records held at
that instant.
Planted faults that must be caught: rising and sinking swapped; the sentences printed with the switch off; the words taken from
the observation before.

## 7. For the operator

| | Question | Recommendation |
| --- | --- | --- |
| Q1 | Should people read beside the time how light it is outside and what the weather is? Two public records, the light and the weather, get a new field with the sentence. Outside agents receive it at once, whatever the switch says. Human players see the light in the picture, and read the weather as a word beside their clock ("Rain"), which is built with #1179. Until then they would know less of the weather than a person run by a model | Yes |
| Q2 | Is it enough to say it of the sky, and to leave lamps and dark rooms to a later design? | Yes: the world knows neither today |
| Q3 | For people run by a model: off at first, and switched on for a whole comparison? | Yes |

## 8. Review record

- r1, red team, 2026-12-29: the direction of twilight was read from noon, which fails in Reykjavik and Fairbanks for about 80 days a
  year (§3.3); which worlds, and a person in no place (§§2, 3.4); the public record (§3.2, Q1); "almost dark" in the morning (§3.3);
  no memory line (§3.4). All five are worked in.
- r2, red team, 2026-12-29: neither client shows the weather (§§2, 3.2, Q1); #1087 is a condition; the limit holds for the weather
  too (§3.1). Worked in.
