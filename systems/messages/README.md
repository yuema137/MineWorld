# messages

Letters between people. A person posts a letter; it is carried for a day or more and put in the recipient's
mailbox at home; the recipient reads it there. What a person has read is their inbox.

## What a world writes

```yaml
# configure/messages.yaml — every key optional; these are the defaults
letter:
  local: "1d"                     # within one postal area
  far: { min: "2d", max: "5d" }   # between postal areas, drawn per letter
  post_hours: "10:00..16:00"      # letters reach mailboxes only within these hours
  postage: { amount: "0" }        # e.g. { amount: "0.82", currency: USD } with postage_payee
  per_day: 20                     # letters one sender may post in any 24 hours (rolling, not per date)
max_recipients: 8
max_body_bytes: 4000
mailbox_max: 64
postal_areas: {}                  # e.g. { town: [flats, cafe], country: [farm] }
seed: 20261209                    # the far-delay draw's seed, part of the world
```

People need a home to receive letters: enable [`home`](../home/README.md) and give them `home: { place: … }`.
Postage above 0 needs `economy` and a `postage_payee` Organization with a wallet.

## What happens

- `send-message { channel: letter, to, body: { text }, reply_to? }` works from anywhere. Every recipient sees the
  whole `to` list. With postage, the sender pays first; a sender who cannot is refused `cannot-pay`.
- The letter arrives at the recipient's home mailbox at the time recorded when it was posted. Nobody learns of an
  arrival while away.
- At home, a person sees the envelopes addressed to them (who, when; never the text) and can `read-message`.
  Elsewhere reading is `TooFarAway`.
- A letter to someone who died, has no home, or whose mailbox is full comes back to the sender.

## Where the rules are

- The decision: [`docs/decisions/ARC-389.md`](../../docs/decisions/ARC-389.md); NFC:
  [`DEP-167`](../../docs/decisions/DEP-167.md).
- The design: [`pr-messages-pack.md`](../../.structured-coding/plans/research-use/pr-messages-pack.md).
- Every field: the generated [`docs/reference/`](../../docs/reference/).

```sh
cargo test -p mineworld-messages
```
