"""World variants of research-plan-social-sim.md (§4; ruling Q-RP-5: copies in the evidence directory only).

Usage: python3.12 make_variants.py REPO OUT_DIR

mt-two-quarters   Market Town plus a second residential place, `cottages` (a copy of `apartments` with its own
                  name and its own doorway further east on the street). Six people live there: their genesis
                  location (if at home) and every routine segment `place: apartments` move to `cottages`.
                  Group A (apartments): alice, carol, erin, grace, ivan, visitor.
                  Group B (cottages):   bob, dev, felix, hana, otto, wanderer.
mt-jobs           Market Town with six jobs instead of three: Bob at the station newsstand (11:00-16:00), Carol
                  at the store (07:00-12:00), Erin at the cafe (13:00-18:00). Each shift lies inside the part of the
                  person's routine already spent at that place; same wage; no production (so stock is unchanged).
mt-two-quarters-decay30  mt-two-quarters with relationships decay at a 30-day half-life (T1 setting).

Composition and authored content in copies only; no shipped file changes.
"""

import os
import re
import shutil
import sys

GROUP_B = ["bob", "dev", "felix", "hana", "otto", "wanderer"]
NEW_JOBS = {
    "bob": ("station-news", "station", "11:00", "16:00"),
    "carol": ("corner-store", "store", "07:00", "12:00"),
    "erin": ("cafe-company", "cafe", "13:00", "18:00"),
}


def read(path):
    with open(path, encoding="utf-8") as handle:
        return handle.read()


def write(path, text):
    with open(path, "w", encoding="utf-8") as handle:
        handle.write(text)


def copy_world(src, dst):
    if os.path.exists(dst):
        shutil.rmtree(dst)
    shutil.copytree(src, dst)
    path = os.path.join(dst, "world.yaml")
    text = read(path)
    text = re.sub(r"^(  id: )\S+", lambda m: m.group(1) + os.path.basename(dst), text, count=1, flags=re.M)
    write(path, text)


def two_quarters(dst):
    places = os.path.join(dst, "places")
    flats = read(os.path.join(places, "apartments.yaml"))
    cottages = flats
    cottages = re.sub(r"^  default: .*$", "  default: The Cottages", cottages, count=1, flags=re.M)
    cottages = re.sub(r"^    zh_Hans: .*$", "    zh_Hans: 小屋", cottages, count=1, flags=re.M)
    cottages = re.sub(r"^  - apartments$", "  - cottages", cottages, count=1, flags=re.M)
    # Its doorway on the street: between the Flats (street x -19700) and the cafe (x 0), on the same frontage line.
    cottages, n = re.subn(r"(    there:\n      x: )-19700", r"\g<1>-9000", cottages, count=1)
    assert n == 1, "apartments passage not found"
    write(os.path.join(places, "cottages.yaml"), cottages)
    world_path = os.path.join(dst, "world.yaml")
    world = read(world_path)
    world, n = re.subn(r"^(places:\n(?:  - .*\n)*?)(  - park\n)", r"\1  - cottages\n\2", world, count=1, flags=re.M)
    assert n == 1, "places list"
    write(world_path, world)
    for key in GROUP_B:
        path = os.path.join(dst, "people", f"{key}.yaml")
        text = read(path)
        text = re.sub(r"(\{ from: \"[0-9:]+\", place: )apartments,", r"\1cottages,", text)
        text = re.sub(r"^(location:\n(?:\s*#.*\n)*\s+place: )apartments$", r"\1cottages", text, count=1,
                      flags=re.M)
        write(path, text)


def jobs(dst):
    for key, (employer, workplace, start, end) in NEW_JOBS.items():
        path = os.path.join(dst, "people", f"{key}.yaml")
        text = read(path)
        assert not re.search(r"^job:", text, re.M), key
        text = text.rstrip("\n") + (
            "\n\n# research-plan-social-sim §4 T3 (jobs-world copy): a shift inside the routine's time at this place.\n"
            f"job:\n  employer: {employer}\n  workplace: {workplace}\n  from: \"{start}\"\n  until: \"{end}\"\n"
            "  wage: 1775\n")
        write(path, text)


def decay(dst):
    os.makedirs(os.path.join(dst, "configure"), exist_ok=True)
    write(os.path.join(dst, "configure", "relationships.yaml"),
          "parameters:\n  - { familiarity_decay: half-life, familiarity_decay_days: 30, "
          "regard_decay: half-life, regard_decay_days: 30 }\n")
    path = os.path.join(dst, "world.yaml")
    text = read(path)
    text, n = re.subn(r"^(configure:\n(?:  - .*\n)+)", r"\1  - relationships\n", text, count=1, flags=re.M)
    assert n == 1
    write(path, text)


GOVERNANCE = """provisions:
  lateness-fines:
    title: Fines for lateness
    in_force: {in_force}
    electorate: {{ tag: {electorate} }}
    quorum: 3
    pass_permille: 501
    voting_minutes: {minutes}
ballots:{ballots}
"""

# The response worlds' voters: three people without a job, so that the outcome is set by their scripted stance
# (always yes / always no) and never by the workers whose response is measured. Issue #769: `in_force: true` at
# genesis is silently inert, so "enacted by configuration" is a ballot that passes (or fails) deterministically
# just after genesis.
RESPONSE_VOTERS = ("dev", "grace", "hana")

EMPLOYMENT = """parameters:
  - { deduction_enabled: false }
  - { while: lateness-fines, deduction_enabled: true, per_late_minute: 5, cap_per_shift: 300 }
"""


def governed(dst, response):
    """GOV-a's governed Market Town (tools/cli/tests/variants/mod.rs `governed`), applied to a copy:
    `governance` after `posture`; configure/governance.yaml and configure/employment.yaml; every person but
    the visitor and the wanderer tagged `resident`.
    response=False: the persuasion world, a ballot of all residents opening on day 1 at 07:00 for 40 hours.
    response=True: the response world, a ballot of RESPONSE_VOTERS (tag `voter`) on day 0 at 07:30 for 2 hours;
    the decision list fixes its outcome."""
    path = os.path.join(dst, "world.yaml")
    text = read(path)
    # After the last of Market Town's `systems:`: `home` since HOME-b (ARC-388), `posture` before it, as the
    # CLI test variant `governed` does.
    for last in ("home", "posture"):
        text, n = re.subn(rf"^  - {last}\n\n", f"  - {last}\n  - governance\n\n", text, count=1, flags=re.M)
        if n:
            break
    assert n == 1, "last system"
    text, n = re.subn(r"^(configure:\n(?:  - .*\n)+)", r"\1  - governance\n  - employment\n", text, count=1,
                      flags=re.M)
    assert n == 1, "configure"
    write(path, text)
    if response:
        ballots = '\n  - { provision: lateness-fines, change: enact, day: 0, at: "07:30" }'
        config = GOVERNANCE.format(in_force="false", electorate="voter", minutes=120, ballots=ballots)
    else:
        ballots = '\n  - { provision: lateness-fines, change: enact, day: 1, at: "07:00" }'
        config = GOVERNANCE.format(in_force="false", electorate="resident", minutes=2400, ballots=ballots)
    write(os.path.join(dst, "configure", "governance.yaml"), config)
    write(os.path.join(dst, "configure", "employment.yaml"), EMPLOYMENT)
    for name in sorted(os.listdir(os.path.join(dst, "people"))):
        if name in ("visitor.yaml", "wanderer.yaml"):
            continue
        person = os.path.join(dst, "people", name)
        body = read(person)
        assert "\ntags:\n" in body, name
        extra = "  - voter\n" if response and name[:-5] in RESPONSE_VOTERS else ""
        write(person, body.replace("\ntags:\n", "\ntags:\n  - resident\n" + extra, 1))


NEWS = ("She heard this morning that the 6:10 train to Harbor City is cancelled tomorrow."
        .replace("She", "{pronoun}"))
ADVOCATE = "She thinks late staff should pay a fine."


def persona_fact(dst, person, sentence):
    """Append a statement of fact to a person's persona summary: a fact about them, never an instruction
    (research-plan-social-sim §2.1 item 4a)."""
    path = os.path.join(dst, "people", f"{person}.yaml")
    text = read(path)
    text, n = re.subn(r"^(  summary: .*\S)$", lambda m: m.group(1) + " " + sentence, text, count=1, flags=re.M)
    assert n == 1, person
    write(path, text)


def forbid_talk_everywhere(dst):
    """configure/conversation.yaml forbidding `talk` in every place, and `conversation` listed under configure:."""
    places = sorted(name[:-5] for name in os.listdir(os.path.join(dst, "places")) if name.endswith(".yaml"))
    regions = "".join(f"  {place}: {{ rules: [ {{ action: talk, effect: forbid }} ] }}\n" for place in places)
    os.makedirs(os.path.join(dst, "configure"), exist_ok=True)
    write(os.path.join(dst, "configure", "conversation.yaml"), "regions:\n" + regions)
    path = os.path.join(dst, "world.yaml")
    text = read(path)
    text, n = re.subn(r"^(configure:\n(?:  - .*\n)+)", r"\1  - conversation\n", text, count=1, flags=re.M)
    assert n == 1
    write(path, text)


CLOSINGS = "  - { longest_minutes: 53, part_after_length: true }\n"
"""Research-world content for conversation closings (CC-a #815, operator ruling Q-CC-2 option A): a 53-minute
length closing, the gamma p99 of Mastroianni et al. (2021) Study 1 (pr-conversation-closings.md §2.1, D-CC-4),
labelled an anti-degeneracy backstop, with parting after it (Q-CC-2b). Playable worlds stay off."""


def research_closings(dst):
    """Add the closings entry to configure/conversation.yaml (creating it, or a `parameters:` list, as needed) and
    list `conversation` under configure: when it is not yet there."""
    os.makedirs(os.path.join(dst, "configure"), exist_ok=True)
    path = os.path.join(dst, "configure", "conversation.yaml")
    text = read(path) if os.path.exists(path) else ""
    assert "longest_minutes" not in text, dst
    if re.search(r"^parameters:\n", text, flags=re.M):
        text, n = re.subn(r"^(parameters:\n)", r"\1" + CLOSINGS, text, count=1, flags=re.M)
        assert n == 1, dst
    else:
        text = (text.rstrip("\n") + "\n" if text else "") + "parameters:\n" + CLOSINGS
    write(path, text)
    world = os.path.join(dst, "world.yaml")
    text = read(world)
    if not re.search(r"^configure:\n(?:  - .*\n)*  - conversation\n", text, flags=re.M):
        text, n = re.subn(r"^(configure:\n(?:  - .*\n)+)", r"\1  - conversation\n", text, count=1, flags=re.M)
        assert n == 1, dst
        write(world, text)


def decline_level(dst, declined):
    path = os.path.join(dst, "configure", "relationships.yaml")
    text = read(path).rstrip("\n")
    assert text.endswith("}"), text
    write(path, text[:-1].rstrip() + f", declined_regard: {declined} }}\n")


def main():
    repo, out = sys.argv[1], sys.argv[2]
    mt = os.path.join(repo, "worlds", "market-town")
    # T2 (research-plan-social-sim §4): the news seeded in one persona, as a fact; hub (Alice) or peripheral (Dev).
    for name, person, pronoun in (("t2-news-hub", "alice", "She"), ("t2-news-peripheral", "dev", "He")):
        dst = os.path.join(out, name)
        copy_world(mt, dst)
        persona_fact(dst, person, NEWS.format(pronoun=pronoun))
    # T2 channel-cut (§2.1 item 4b): the hub news world with `talk` forbidden in every place.
    dst = os.path.join(out, "t2-news-hub-cut")
    copy_world(mt, dst)
    persona_fact(dst, "alice", NEWS.format(pronoun="She"))
    places = sorted(name[:-5] for name in os.listdir(os.path.join(dst, "places")) if name.endswith(".yaml"))
    regions = "".join(f"  {place}: {{ rules: [ {{ action: talk, effect: forbid }} ] }}\n" for place in places)
    os.makedirs(os.path.join(dst, "configure"), exist_ok=True)
    write(os.path.join(dst, "configure", "conversation.yaml"), "regions:\n" + regions)
    path = os.path.join(dst, "world.yaml")
    text = read(path)
    text, n = re.subn(r"^(configure:\n(?:  - .*\n)+)", r"\1  - conversation\n", text, count=1, flags=re.M)
    assert n == 1
    write(path, text)
    # T3: the persuasion world with an advocate (Grace, a voter without a job).
    dst = os.path.join(out, "mt-jobs-ballot-advocate")
    copy_world(mt, dst)
    jobs(dst)
    governed(dst, False)
    persona_fact(dst, "grace", ADVOCATE)
    # T3 matched talk-forbidden pair (prereg-t3-vote.md, Q-RP-9): ballot and advocate worlds with talk forbidden.
    for name, advocate in (("mt-jobs-ballot-cut", False), ("mt-jobs-ballot-advocate-cut", True)):
        dst = os.path.join(out, name)
        copy_world(mt, dst)
        jobs(dst)
        governed(dst, False)
        if advocate:
            persona_fact(dst, "grace", ADVOCATE)
        forbid_talk_everywhere(dst)
    # T1: the decline penalty at 0 and -100 (the default -30 is mt-two-quarters-decay30 itself).
    for declined in (0, -100):
        dst = os.path.join(out, f"mt-two-quarters-decay30-decl{abs(declined)}")
        copy_world(mt, dst)
        two_quarters(dst)
        decay(dst)
        decline_level(dst, declined)
    main_core(repo, out)
    # `--closings` (third argument): every generated world gets the research closings content (CC-a, Q-CC-2).
    # Used for worlds-v7/, the worlds of every LM session from the cost re-estimate on; worlds/ keeps the phase-1
    # worlds as their runs recorded them.
    if len(sys.argv) > 3 and sys.argv[3] == "--closings":
        for name in sorted(os.listdir(out)):
            if name.startswith("t2-news"):
                # The r2 persona-seeded T2 worlds are superseded by prereg-t2 r3 (notices seeding, after #799).
                shutil.rmtree(os.path.join(out, name))
                continue
            research_closings(os.path.join(out, name))


def main_core(repo, out):
    mt = os.path.join(repo, "worlds", "market-town")
    dst = os.path.join(out, "mt-two-quarters")
    copy_world(mt, dst)
    two_quarters(dst)
    dst = os.path.join(out, "mt-two-quarters-decay30")
    copy_world(mt, dst)
    two_quarters(dst)
    decay(dst)
    dst = os.path.join(out, "mt-jobs")
    copy_world(mt, dst)
    jobs(dst)
    # T3 (research-plan-social-sim §4): the persuasion (ballot) world, and the response world, whose in-force /
    # not-in-force arms differ only in the voters' decision list (t3-resp-on / t3-resp-off).
    for name, response in (("mt-jobs-ballot", False), ("mt-jobs-resp", True)):
        dst = os.path.join(out, name)
        copy_world(mt, dst)
        jobs(dst)
        governed(dst, response)


if __name__ == "__main__":
    main()
