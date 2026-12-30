## ARC-55 — Which licences a pack may carry: a default policy, typed, overridable per world

**Date** 2026-10-08 · **Approved by** the primary session at PR E-b's design freeze (step-16 §15.0,
FQ-b2 as changed) · **Implements** [`MODULE_SPEC.md`](MODULE_SPEC.md) §4.1,
[`PACKAGE_FORMAT.md`](PACKAGE_FORMAT.md) §5.0 · **Relates to** `DEP-8`, `DEP-21`, `ARC-53`, `ARC-54`,
`ARC-61` · **Design** `.structured-coding/plans/mvp0/step-16-packages.md` §4.7, §15 (S16, PR E-b)

**Problem.** MineWorld redistributes what a world is composed of, and "a pack whose licence cannot be
resolved cannot be redistributed" (`PACKAGE_FORMAT.md` §5). `ARC-53` checks that a licence *is* an SPDX
expression; nothing yet judged whether it is one MineWorld may redistribute under MIT. MineWorld is a
framework, so the judgement is a default a world may change, not a rule fixed in code.

**Choice.**

1. **The default allow-list** is the common permissive set compatible with MIT redistribution: `MIT`,
   `Apache-2.0`, `BSD-2-Clause`, `BSD-3-Clause`, `ISC`, `Zlib`, `CC0-1.0`, `Unlicense`.
2. **An expression is judged by `spdx`'s own evaluator** (`DEP-21`): allowed when it can be satisfied
   with listed identifiers alone, a requirement carrying a `WITH` addition or `+` counting as not
   listed. `MIT OR GPL-3.0-only` is allowed (one branch suffices); `MIT AND GPL-3.0-only` is not. A
   refusal names the pack, its expression, the identifiers that failed and the allowed ones.
3. **The policy is a typed value**, `mineworld_packages::LicencePolicy`, passed to the resolver rather
   than read from a constant; `LicencePolicy::default()` is the list above.
4. **It applies at resolution** (`ARC-54` point 4) — to the world's own licence when stated, every
   required pack, and every enabled system's pack — and in `mineworld packs validate`. `packs list` and
   `packs show` print licences and do not judge them. `cargo-deny` over the whole Cargo graph in CI
   remains S16 E-c's and S13's.
5. **Overridable per world, through no key of its own.** When the generic configuration seam lands
   (`ARC-61`, S17's PL-a), a world's `configure/packages.yaml` decodes into `LicencePolicy` and replaces
   the default for that world, narrowing or extending it. Until then every world uses the default. No
   `world.yaml` key is added for it.

**Options considered.** (a) A closed list hard-coded in the resolver — rejected: a framework must let a
world decide. (b) A dedicated `license_policy:` key in `world.yaml` — rejected at freeze: one generic
seam for configuration, not a bespoke key per concern. (c) A typed default overridable through the
generic seam — chosen.

**Candidates left out of the default, on purpose.** `CC-BY-4.0` requires attribution, which MineWorld
does not yet track; it is the first candidate for asset packs once it does. Copyleft licences
(`CC-BY-SA-*`, `GPL-*`) stay out, for `DEP-8`'s reason.

**Note, 2026-10-08 (S17, PR IL-b; QIA-1, QIB-7) — point 5 is wired.** `packages` is a framework key of
`configure:` (`ARC-61` note). When a world lists it, `configure/packages.yaml` is decoded straight into
`LicencePolicy` (`{ allowed: [...] }`, each identifier checked against the SPDX list; a refusal is
`LicencePolicyInvalid`, with its line and column) right after the world's systems resolve and before its
requirements do, and that policy replaces the default for the world: in resolution and in `mineworld
packs validate <world dir>`. `packs validate <pack dir>` keeps the default. The policy is not world
state: it is never seeded and never drift-checked, and is read again at every read, including every
resume.

**Note, 2026-12-25 — the default also allows the project's own licence.** *Approved by the operator, 2026-12-26.*
The project's own work, the bundled System Packs included, moved from MIT to MITNC-1.0 (#970), written
`LicenseRef-MITNC-1.0` because it is not on the SPDX list. The default did not allow it, so no world with a bundled pack
could start.

- `LicencePolicy::default()` now lists `LicenseRef-MITNC-1.0` beside the eight. It is not permissive in the sense of
  point 1: it excludes a named party. It is here because the framework cannot refuse its own packs.
- It is the one `LicenseRef` a policy can name. Any other is refused, in a policy and in a pack, since the name alone does
  not say what it stands for.
- A world that states its own `allowed` list replaces the default, so it must name `LicenseRef-MITNC-1.0` as soon as it
  uses a bundled pack. A list written before this note must be extended.
- `deny.toml` and `packaging/about.toml` follow. `cargo about` finds no licence text in the project's own crates, warns, and
  leaves them out of a bundle's third-party notices. They are not third parties, and the bundle ships `LICENSE` beside them.

**Note, 2026-12-29 — the shipped worlds and goods follow (operator approved).** `worlds/market-town`, `worlds/lakeside`,
`worlds/social-cafe` and the Entity Pack `entities/modern-goods` still said MIT. They state `LicenseRef-MITNC-1.0` now, as
the project they are part of. No save is affected: a licence is no world state.

- **Earlier ruling this changes:** step-16 FQ-3, "the presentation packs and the three worlds declare `license: MIT`", for the
  three worlds. The presentation packs still state MIT.
- **Copies taken earlier under MIT stay under MIT.** `modern-goods` 0.2.0 therefore exists under both licences: its content did
  not change, so its version did not either.
- **A world written by `mineworld create` still states MIT** (`ARC-54`), with a comment that the choice is its author's.
  Stating the project's licence there would decide for somebody else's work.
- A world that requires `modern-goods` and states its own `allowed` list must name `LicenseRef-MITNC-1.0`, as for any
  bundled pack.
