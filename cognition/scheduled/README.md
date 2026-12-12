# mineworld-scheduled

Scheduled acts: things a seat does at a set world time, through the world's own offers and judgement, on top
of whatever model decides the rest of its day. The station clerk posts the morning's service notice at 07:30;
the people who follow that topic read it in their inbox.

```yaml
# decisions.yaml
scheduled:
  - seat: hana
    acts:
      - { day: 19742, at: "07:30", act: publish-notice, topic: rail,
          text: "The 08:10 to the coast is cancelled.", valid_for_minutes: 240 }
```

Each act fires at most once: at the first consult in its window (60 minutes by default) where the world
offers it. A refused act is not retried. To see what happened in a save:

```sh
mineworld decisions <world> --schedule-report <save>
```

The same schedule works for rule, motivated and LM seats. The rules and every field:
[`docs/MODULE_SPEC.md`](../../docs/MODULE_SPEC.md) §4.1 rule 9 and §8.1; the design:
[`pr-scheduled-acts.md`](../../.structured-coding/plans/research-use/pr-scheduled-acts.md).
