# Handoff: LT-s, sleep at home or as an invited guest

Design: `pr-lt-s-sleep-home.md` (frozen: r2, with r3 in §12 and r4 in §10a). Branch `impl/lt-s`.

- **What has been run:** §11 of the design.
- **Ruled 2026-12-29:** R3-1 (19a), R3-2 (19b) and r4 (19c), all as recommended; see §12 and §10a.
- **To add R3-1:** `place::may_sleep_at` makes the refusal; the pack's `word_refusal` and
  `word_offer` word it; `reason.not-my-home` goes into the shared locale; mutants M-s13 to M-s15.
- **After this pull request:** a small one that lets the generated town's specification set `own_home_only: true`.
- **Merge day:** it makes older saves of worlds with `sleep` unreadable, so never between two arms of one comparison.
