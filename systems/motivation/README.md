# systems/motivation/

**`mineworld-motivation`**: a person gets lonely when alone too long, and has had enough after enough
company — sooner or later depending on who they are.

```text
configure   configure/motivation.yaml   half-lives, contact facts, band thresholds, curves, trait binding
emits       motivation-interactions-configured   at genesis only
owns        Motivation (`motives`)   on a person: the social balance, when it was true, the contact they are in
discloses   motives        to the person alone: company, solitude, food and sleep urges with words;
                           company and solitude in the shared `felt` list
publishes   next_band_change   for hosts only (when a word will change); never shown to anyone
depends on  nothing        it hears arrivals, traits, conversations, group activities, provisions
```

Each person has one **social balance** from −1 000 (had enough company) to +1 000 (wanting company).
Alone, it drifts toward +1 000; in a conversation or a group activity, toward −1 000. Nothing is written
while it drifts: the pack stores the level and the moment it was true, and works out the rest when read.

A world chooses which trait, if any, sets how fast each drift goes — an MBTI score, a Big Five level or a
narrower facet from any trait pack — by naming it in its configuration. The pack names no trait itself.

Specification: [`pr-mt1-traits-social.md`](../../.structured-coding/plans/research-use/pr-mt1-traits-social.md),
[`docs/MODULE_SPEC.md`](../../docs/MODULE_SPEC.md) (the `motivation` section).
