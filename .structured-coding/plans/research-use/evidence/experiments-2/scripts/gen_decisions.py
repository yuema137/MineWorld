"""Write the T3 decision lists (research-plan-social-sim §4 T3) into DIR.

Usage: python3.12 gen_decisions.py DIR
t3-<model>-p<base>.yaml: every seat <model> (rule | motivated), boundary commute so lateness occurs, one stance
on lateness-fines with base <base> per mille and no own-lateness term (as tools/cli/tests/governance_vote.rs).
"""

import os
import sys

TEMPLATE = """# T3 (research-plan-social-sim §4): every seat {model}, boundary commute (lateness occurs), one stance on
# lateness-fines with base {base} per mille and no own-lateness term. Built like tools/cli/tests/governance_vote.rs.
models:
  {model}:
    parameters:
      commute: {{ mode: at-boundary }}
{needs}      governance: {{ stances: [ {{ provision: lateness-fines, base: {base}, per_own_lateness: 0 }} ] }}
default: {model}
"""


RESPONSE = """# T3 response arm "{arm}" (research-plan-social-sim §4 T3 H3.4): every seat {model} with boundary commute; the
# three voters of mt-jobs-resp (dev, grace, hana) vote {vote} on lateness-fines with certainty, so the Provision is
# {state} from about 07:30 on day 0. A stance with base 2000 always favours, -1000 never (rule-controller
# governance.rs). Non-voters hold the same stance and are simply not offered a vote.
models:
  {model}:
    parameters:
      commute: {{ mode: at-boundary }}
{needs}      governance: {{ stances: [ {{ provision: lateness-fines, base: {base}, per_own_lateness: 0 }} ] }}
default: {model}
"""


def main():
    out = sys.argv[1]
    for model in ("rule", "motivated"):
        needs = ("      needs: { chance_spend_permille: 0, wake_spread_minutes: 180 }\n" if model == "rule" else "")
        for arm, vote, state, base in (("on", "yes", "in force", 2000), ("off", "no", "never in force", -1000)):
            with open(os.path.join(out, f"t3-resp-{arm}-{model}.yaml"), "w", encoding="utf-8") as handle:
                handle.write(RESPONSE.format(arm=arm, model=model, vote=vote, state=state, base=base, needs=needs))
    for model in ("rule", "motivated"):
        needs = ("      needs: { chance_spend_permille: 0, wake_spread_minutes: 180 }\n" if model == "rule" else "")
        for base in (300, 500, 700):
            with open(os.path.join(out, f"t3-{model}-p{base}.yaml"), "w", encoding="utf-8") as handle:
                handle.write(TEMPLATE.format(model=model, base=base, needs=needs))


if __name__ == "__main__":
    main()
