#!/bin/sh
# RP-b1 mutants (frozen §7.4 M-b2, M-b4; red team C2 M-r1, M-r2, M-r3, M-g1, M-h1). Each is planted with subst.pl,
# the named tests run, and the file restored from HEAD. Prints the failing tests per mutant.
cd /Users/yuema137/mineworld-worktrees/impl-rp-b1 || exit 1
S=/private/tmp/claude-501/-Users-yuema137-MineWorld/64c4f5c0-38d3-474d-bf6e-27af3609b29c/scratchpad/tools/subst.pl
show() { grep -E "^test .* FAILED|panicked at|test result: FAILED" | head -8; }
mutant() {
  name=$1; file=$2; old=$3; new=$4; shift 4
  echo "== $name ($file)"
  perl $S "$file" "$old" "$new" || { echo "NOT PLANTED"; return; }
  cargo test -q "$@" 2>&1 | show
  git checkout -q -- "$file"
}
mutant M-b2 cognition/decision/src/rate.rs \
  "    let exposure = u64::from(rate.0)
        .saturating_mul(seconds)
        .saturating_mul(1_000)
        / HOUR;" \
  "    let p900 = f64::from(rate.0) * 900.0 / 3_600_000.0;
    let exposure = ((1.0 - (1.0 - p900.min(1.0)).powf(seconds as f64 / 900.0)) * 1_000_000.0) as u64;" \
  -p mineworld-decision
mutant M-b4 tools/cli/src/run/schedule.rs \
  "            let elapsed = begun.replies.elapsed(k, at, self.pace);" \
  "            let elapsed = self.pace;" \
  -p mineworld-cli --test reply_consults
mutant M-r1 cognition/rule-controller/src/initiative.rs \
  "            let width = chance_ppm(band.rate, elapsed) * untaken / MILLION;" \
  "            let width = chance_ppm(band.rate, elapsed) + 0 * untaken;" \
  -p mineworld-rule-controller initiative
mutant M-r2 cognition/rule-controller/src/initiative.rs \
  "            let Some(would) = band.would else {
                continue;
            };" \
  "            let would = band.would.unwrap_or(None);" \
  -p mineworld-rule-controller initiative
mutant M-r3 cognition/rule-controller/src/initiative.rs \
  "pub(crate) const JOINT_DRAW: u64 = 7;" \
  "pub(crate) const JOINT_DRAW: u64 = 2;" \
  -p mineworld-cli --test decisions with_no_decision_list_run_prints_what_the_base_printed
mutant M-g1 cognition/motivated/src/model.rs \
  "    let initiative = draw.ppm(INITIATIVE_DRAW) < chance_ppm(settings.initiative, elapsed);" \
  "    let initiative = draw.ppm(INITIATIVE_DRAW) < chance_ppm(settings.initiative, elapsed) || true;" \
  -p mineworld-motivated
mutant M-h1 tools/cli/src/hosted.rs \
  "        reply_instant(&*self.model, observer, fact)" \
  "        reply_instant(&*self.model, observer, fact).filter(|_| false)" \
  -p mineworld-cli --test hosted_replies
git status --short
