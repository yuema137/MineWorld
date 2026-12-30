# Handoff: LT-s, sleep at home or as an invited guest

Design: `pr-lt-s-sleep-home.md` (r2 frozen; §12 says what is proposed and what is in force). Branch `impl/lt-s`.

- **What has been run:** §11 of the design.
- **Open with the operator:** R3-1 (the refusal's own code and words) and R3-2 (how P-10 counts a collapse).
- **To add R3-1 when it is approved:** `place::may_sleep_at` makes the refusal; the pack's `word_refusal` and
  `word_offer` word it; `reason.not-my-home` goes into the shared locale; mutants M-s13 to M-s15.
- **After this pull request:** a small one that lets the generated town's specification set `own_home_only: true`.
- **Merge day:** it makes older saves of worlds with `sleep` unreadable, so never between two arms of one comparison.
