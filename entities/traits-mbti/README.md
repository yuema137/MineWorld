# traits-mbti

Four MBTI preference axes for a Person, as continuous scores from −1 to +1:
`traits-mbti.ei` (+ extraverted), `sn` (+ intuitive), `tf` (+ feeling), `jp` (+ perceiving).

- Author a score in a person file (`attributes: { traits-mbti.ei: -0.8 }`), or sample it from
  `us-adults-mbti` (use `us-adults-mbti-pooled` when the world does not sample sex).
- The `motivation` pack can use a score through its trait binding — for example, `ei` setting how
  fast someone gets lonely. Nothing in the code names MBTI.

Specification: [`pr-mt1-traits-social.md`](../../.structured-coding/plans/research-use/pr-mt1-traits-social.md),
[`docs/MODULE_SPEC.md`](../../docs/MODULE_SPEC.md) §4.1. Sources: [`SOURCE.md`](SOURCE.md).

MBTI and Myers-Briggs are trademarks of The Myers-Briggs Company. MineWorld uses the names
descriptively; it does not administer, reproduce or score the instrument, and these four scores are a
model of its preference axes.
