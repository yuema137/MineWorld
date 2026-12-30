# systems/sleep/

**`mineworld-sleep`**: a person lies down to sleep for a while, and gets up again.

```text
provides    sleep { for }      minutes; the alarm is now + for (15 … 840 unless the world says otherwise)
            sleep-until { at } until an instant in the same bounds; offered ready-made for the next morning
            wake  { }          get up
            invite-to-stay { } the person in front of you may stay the night at your home
emits       fell-asleep        to the room; it does not carry the alarm
            alarm-set          to the sleeper only
            woke               with the reason: alarm, asked, addressed or acted
            invited-to-stay    to host and guest only
owns        Asleep             on a sleeping person, and one sleep Process ending at the alarm
discloses   asleep             to anyone who sees the sleeper; the alarm only to the sleeper
            sleep-terms        one's own bounds for `for`, where one is
            stay-invitations   who asked one to stay the night, where, and until when; to the guest only
            sent-stays         whom one asked, where, and until when; to the host only
depends on  presence
```

Where you may sleep is the world's choice. With no `configure/sleep.yaml`, people sleep at places
tagged `residential`. A world widens or narrows that with rules, for example
`- { action: sleep, place: bench, effect: permit }`.

With `own_home_only: true`, people sleep in their own home and not in a neighbour's, unless somebody who
lives there asks them to stay; that lasts until the next morning. It needs the [`home`](../home/README.md)
pack. A rule still decides first, so an inn is one line. Give somebody with no home such a place: otherwise
they sleep only as a guest, or where they are when sleep overcomes them ([`ARC-416`](../../docs/decisions/ARC-416.md)).

A sleep ends four ways: the alarm rings, the sleeper asks to `wake`, somebody talks to them (unless
the world sets `woken_by_talk: false`), or they walk or speak. `movement` and `conversation` never
learn that sleep exists. Removing this pack removes its four actions and nothing else.

`sleep-until` is `sleep` with an exact alarm: the world's `sleep` rules govern it, and the morning it is
offered for is the world's `morning_minute` (07:00 unless the world says otherwise; [`ARC-373`](../../docs/decisions/ARC-373.md)).

```sh
cargo test -p mineworld-sleep
```

The decision is [`ARC-283`](../../docs/decisions/ARC-283.md); the section is specified in
[`MODULE_SPEC.md`](../../docs/MODULE_SPEC.md) §4.2. Design and evidence:
[`pr-s35-na-sleep.md`](../../.structured-coding/plans/mvp0/pr-s35-na-sleep.md).
