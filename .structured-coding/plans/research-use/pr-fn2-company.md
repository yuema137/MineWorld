# PR FN-2: the wish for company eases among people and returns when they are gone

## DRAFT: for the operator's ruling. Not frozen; nothing here is implemented. Not part of the freeze of `ARC-401` or `ARC-402`.

**Audit base:** `origin/main @ 3402ec52d`. **Evidence date:** 2026-12-23. All behavioural figures are EXPLORATORY.
**Owner:** `motivation`. **Decision record:** `ARC-403`, proposed.
**Companion:** [`pr-fn-felt-needs.md`](pr-fn-felt-needs.md) (hunger), whose §1 holds the measurements and whose §7 holds the experiment's method.
**Binding:** `ENGINEERING_RULES.md` §23; `ARC-395`, `ARC-397`; [`motivation.md`](motivation.md) §4; [`pr-mt2-drive-occasions.md`](pr-mt2-drive-occasions.md) (on its own branch until it merges).

---

## 1. The question

`lonely` is a last word. In five sessions people spoke first in 90 % of the decisions their loneliness prompted and in 15 % of the others, and they stood at that word for 68 % of the time.
An earlier draft let the wish return every 240 minutes after the last contact. That is a timer: nothing happens to the person, and no source gives the interval. It is offered here openly as an interim (§4), not as a model of a person.
This document looks for something that *happens* to the person.

## 2. What the sources say about each candidate cause

| Cause | Source | Read | Finding | Usable? |
| --- | --- | --- | --- | --- |
| being among people, or alone | Compernolle et al. 2021 (corrected 2024), *Soc Sci Med* 285:114307 | abstract | 342 older adults asked by phone through the day: being with others, or away from home, went with less loneliness | **yes**, for the direction |
| | van Roekel et al. 2018, *J Clin Child Adolesc Psychol* 47:888 | abstract | three samples of adolescents: the loneliest felt lonelier when alone, and gained more from close company | yes, for the direction |
| | Culbreth et al. 2021, *J Abnorm Psychol* | abstract | people with schizophrenia: no reliable difference between alone and with others | against, in one group |
| | Stavrova & Ren 2023, *J Happiness Stud* 24:1841 | abstract | 3,035 people: company did **not** make loneliness hurt less, and lonely people felt no better in it | against a strong effect: people alone in a crowd stay lonely |
| being left out | Maner et al. 2007, *J Pers Soc Psychol* 92:42 | abstract | six experiments: people who were shut out wanted new contacts more, but not with those who had shut them out | yes. **Already in the world:** an unanswered line raises the need (MC-1) |
| | Büttner et al. 2025, *J Pers Soc Psychol* 129:870 | abstract | in daily life it happens two or three times a week; a mild case leads people to reach out, a severe one to withdraw | same |
| seeing others talk | — | — | nothing found | no |
| an evening alone at home | — | — | nothing found on evenings as such | only as "being alone" |

No source gives a size or a speed for any of these.

## 3. D-FN2-1 · The proposed rule

`motivation` keeps the social balance as it is. The word is read from a felt level:

```text
felt  = level × (1 − ease × among)
among   moves toward 1 while another waking person is in the same Place, toward 0 while none is; half-life 20 min
```

```yaml
# configure/motivation.yaml
company_feeling: level             # level | among-people;  `level` is the default and is today's behaviour
among_ease_permille: 500           # 0 … 1 000   authored
among_half_life_minutes: 20        # 1 … 240     authored
```

- A lonely person who comes into a café feels somewhat less lonely after a while (`wanting company`), and lonely again some time after the others have left or they have gone home. Both changes are caused by people coming and going.
- Presence does **not** meet the need. Only contact lowers the level, as today.
- `among` moves one way between two facts, so the next change has one exact instant and MT-2's channel can name it. The facts are arrivals, departures, sleeping and waking.
- The half-life stops one passer-by from causing two thoughts.
- It is evaluated for every Person whatever drives them, names no act, and is removed with `level`. `drive` feels it through the same bands.

**What it will not do.** Replaying the five sessions' decisions ([`evidence/felt-needs/among_people.py`](evidence/felt-needs/among_people.py)), a lonely person's word would come back about **0.4 times a day** and ease as often, in 9.4 lonely waking hours.
At an ease of 400 it would never change at all. People were mostly either among others or alone for long stretches. **So this rule is defensible and mostly leaves the silence in place.** The figure is rough: presence is known only at a person's own decisions.

## 4. The alternatives

| | What it does | For | Against |
| --- | --- | --- | --- |
| **A. Among people** (§3) | returns when the person is alone again | caused by the world; the direction has sources | about 0.4 returns a day; two authored numbers; in one large study company did not make loneliness hurt less |
| **B. An interim timer**, `company_every_minutes: 240` | returns every 4 h since the last contact | about 4 returns in a lonely day | **a timer, not a cause** (§23.2 (c)). From Hofmann's figures the average adult has a wish for contact about once in 15 waking hours; 4 h is 3.8 times that and was chosen by us. It would need an operator exception to E-4 with an end date |
| **C. Leave company alone** | — | invents nothing | the word speaks once |
| D. People differ in when they return, by a random draw | — | — | dice in place of a cause |

**Recommended: C now, and A as the next step** after the hunger experiment has shown whether a returning feeling does anything that asking does not. If it does not, A is not worth building. B is not recommended.
MT-2, MC-2 and the ruling that a `drive` person may walk up to somebody already change how lonely people find each other, and should be measured first.

## 5. If A is built

- **Cost in calls:** about 0.8 consults, or 1.3 calls, a person-day (+2 %).
- **Persistence:** `motivation` version 2 and component schema 2 (`among`, its instant). No bundled world installs `motivation`; only test and research worlds move.
- **Tests:** the next change is exact against a scan of every second; a sleeping companion does not count; a kill and resume between a departure and the return changes nothing; `level` is today byte for byte.
- **Experiment:** two arms with the method of `pr-fn-felt-needs.md` §7, A and its matched reminder, ten sessions, about US$7, hard stop US$9. With 0.4 returns a day, 165 person-days give about 70 returns an arm. That can show a large effect only.
- **Size:** one PR in `motivation`. No Controller, client, host or contract edit.

## 6. Question for the operator

| Q | In plain words | Recommendation | Cost |
| --- | --- | --- | --- |
| Q-FN2-1 | Loneliness is felt once and then goes quiet. We found no study that says when it comes back. We can (A) let it ease among people and return when they are gone, which is realistic but by our estimate it would return only every second or third day; (B) bring it back every 4 hours by a clock, which we made up, as a declared stopgap; or (C) leave it for now | **C now, then A** if the hunger experiment shows that a returning feeling helps | C: none. A: one PR and about US$7. B: about 8 more thoughts a day for a lonely person, and an exception to the rule against timers |

## 7. Ledger (live)

| Item | State |
| --- | --- |
| Red-team review | [ ] the 240-minute rule was rejected 2026-12-23; this text awaits review |
| Operator ruling | [ ] open |
| Freeze | [ ] not frozen |
