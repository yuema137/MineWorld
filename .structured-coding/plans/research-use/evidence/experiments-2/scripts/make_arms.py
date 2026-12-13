"""Build every batch-1 arm world as a copy of a shipped World Pack, by composition and configuration only.

Usage: python3.12 make_arms.py REPO OUT_DIR

Every arm is a copy under OUT_DIR (never under the repository's worlds/). What each arm changes is
stated in ARMS below and in experiments-1.md. No system, kernel, contract, controller or shipped world
file is edited. Each copy keeps its source's world id replaced by the arm's directory name.
"""

import os
import re
import shutil
import sys


def copy(src, dst):
    if os.path.exists(dst):
        shutil.rmtree(dst)
    shutil.copytree(src, dst)
    path = os.path.join(dst, "world.yaml")
    text = read(path)
    text = re.sub(r"^(  id: )\S+", lambda m: m.group(1) + os.path.basename(dst), text, count=1,
                  flags=re.M)
    write(path, text)


def read(path):
    with open(path, encoding="utf-8") as handle:
        return handle.read()


def write(path, text):
    with open(path, "w", encoding="utf-8") as handle:
        handle.write(text)


def configure(dst, key, body):
    """Add configure/<key>.yaml and list the key under `configure:` (creating the list if absent)."""
    os.makedirs(os.path.join(dst, "configure"), exist_ok=True)
    write(os.path.join(dst, "configure", f"{key}.yaml"), body)
    path = os.path.join(dst, "world.yaml")
    text = read(path)
    if re.search(r"^configure:\n", text, re.M):
        text = re.sub(r"^(configure:\n(?:  - .*\n)+)", lambda m: m.group(1) + f"  - {key}\n", text,
                      count=1, flags=re.M)
    else:
        text = text.rstrip("\n") + f"\n\nconfigure:\n  - {key}\n"
    write(path, text)


def set_routine(dst, person, routine_lines):
    """Replace a person's `routine:` list (the schedule pack's authored day) with the given entries."""
    path = os.path.join(dst, "people", f"{person}.yaml")
    text = read(path)
    new = "routine:\n" + "".join(f"  - {line}\n" for line in routine_lines)
    text, n = re.subn(r"^routine:\n(?:  - .*\n)+", new, text, count=1, flags=re.M)
    assert n == 1, person
    write(path, text)


def set_job_field(dst, person, field, value):
    path = os.path.join(dst, "people", f"{person}.yaml")
    text = read(path)
    text, n = re.subn(rf"^(  {field}: ).*$", lambda m: m.group(1) + value, text, count=1, flags=re.M)
    assert n == 1, (person, field)
    write(path, text)


def remove_system(dst, system):
    path = os.path.join(dst, "world.yaml")
    text = read(path)
    text, n = re.subn(rf"^  - {re.escape(system)}\n", "", text, count=1, flags=re.M)
    assert n == 1, system
    write(path, text)


def build(repo, out):
    mt = os.path.join(repo, "worlds", "market-town")
    sc = os.path.join(repo, "worlds", "social-cafe")

    def arm(name, src=mt):
        dst = os.path.join(out, name)
        copy(src, dst)
        return dst

    # Voice range (sensitivity for encounter and network results).
    for rng in (1500, 6000):
        dst = arm(f"mt-range{rng}")
        configure(dst, "conversation", f"parameters:\n  - {{ range: {rng} }}\n")
    # Rules-in-use: talk forbidden in the café (a region rule of conversation's own section).
    dst = arm("mt-cafe-talkban")
    configure(dst, "conversation", "regions:\n  cafe: { rules: [ { action: talk, effect: forbid } ] }\n")
    # Rules-in-use: invitations forbidden in the café.
    dst = arm("mt-cafe-inviteban")
    configure(dst, "group-activity",
              "regions:\n  cafe: { rules: [ { action: invite, effect: forbid } ] }\n")
    # Overhearing removed: spoke heard by speaker and listener only (diffusion heard-vs-told).
    dst = arm("mt-spoke-private")
    configure(dst, "conversation", "consequences:\n  - { fact: spoke, audience: participants }\n")
    # Memory knock-out: listeners keep no line (rule recall and relay lines vanish).
    dst = arm("mt-remember-off")
    configure(dst, "conversation", "consequences:\n  - { fact: spoke, remember: off }\n")
    # Placebo: an unrelated configuration (currency symbol) changed.
    dst = arm("mt-placebo-currency")
    path = os.path.join(dst, "configure", "economy.yaml")
    text = read(path)
    text2 = re.sub(r"(symbol:\s*)\"?[^\"\n]*\"?", r'\1"US$"', text, count=1)
    assert text2 != text, "economy.yaml has no symbol to change"
    write(path, text2)
    # Perturbation through a social channel: the three workplace residents (Dev, Grace, Hana) keep
    # their days' places but move to a late shift; their café / park visits move with them.
    dst = arm("mt-shift-late")
    set_routine(dst, "dev", ['{ from: "12:00", place: park, label: run }',
                             '{ from: "16:00", place: workplace, label: work }',
                             '{ from: "22:00", place: apartments, label: home }'])
    set_routine(dst, "grace", ['{ from: "13:00", place: cafe, label: coffee }',
                               '{ from: "16:00", place: workplace, label: work }',
                               '{ from: "22:00", place: apartments, label: home }'])
    set_routine(dst, "hana", ['{ from: "13:00", place: workplace, label: work }',
                              '{ from: "19:00", place: cafe, label: coffee }',
                              '{ from: "22:00", place: apartments, label: home }'])
    # Contention: the café's sandwich production cut from 66 to 22 a full shift.
    dst = arm("mt-scarce")
    path = os.path.join(dst, "people", "alice.yaml")
    text = read(path)
    text2 = text.replace("sandwich: 66,", "sandwich: 22,")
    assert text2 != text
    write(path, text2)
    dst = arm("mt-scarce6")
    path = os.path.join(dst, "people", "alice.yaml")
    text = read(path)
    text2 = text.replace("sandwich: 66,", "sandwich: 6,")
    assert text2 != text
    write(path, text2)
    # Relationship increments (sensitivity for B1-NET).
    for name, body in (("mt-rel-f5", "{ spoke_familiarity: 5 }"), ("mt-rel-f20", "{ spoke_familiarity: 20 }"),
                       ("mt-rel-decl100", "{ declined_regard: -100 }")):
        dst = arm(name)
        configure(dst, "relationships", f"parameters:\n  - {body}\n")
    # Decay sensitivity for B1-SCALE (duration): familiarity and regard halve in 30 days.
    dst = arm("mt-rel-halflife30")
    configure(dst, "relationships",
              "parameters:\n  - { familiarity_decay: half-life, familiarity_decay_days: 30, "
              "regard_decay: half-life, regard_decay_days: 30 }\n")
    # Controller feedback knock-out: Social Café without the relationships pack, so `motivated`'s
    # liking/regard considerations read every counterpart as unknown.
    dst = arm("sc-norel", sc)
    remove_system(dst, "relationships")
    dst = arm("mt-norel")
    remove_system(dst, "relationships")
    dst = arm(os.path.join("lk-norel", "lakeside"), os.path.join(repo, "worlds", "lakeside"))
    remove_system(dst, "relationships")


if __name__ == "__main__":
    build(sys.argv[1], sys.argv[2])
