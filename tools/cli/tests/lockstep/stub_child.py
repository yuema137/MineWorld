"""A scripted cognition child for `tools/cli/tests/lockstep_run.rs`: the lockstep frames, and no model.

Standard library only, run with `-I` by the workspace's interpreter. It plays the child's side of
`tools/cli/src/lockstep/frames.rs` deterministically from what it is sent, so that the run's history is a function of
the pack, the seed and this script, whatever the wall time:

    --mode quiet        every step is done at once, nothing submitted
    --mode talk         every --every-th step, `talk` to the first person the observation offers it to (if any)
    --mode twice        as talk, then an `invite` to coffee to the same person in the same step (two submits at one
                        instant; a second `talk` would be refused, since her line holds the floor, ARC-393)
    --mode six          six submits in the first step that offers `talk` (the run refuses the sixth); --every is
                        not read: a fixed step would hit an offer only while the residents' behaviour happens to
                        bring someone into reach then (RP-b1 moved it, ARC-392)
    --mode impostor     as talk, but the request names the other person as its actor
    --mode talk-then-fatal  as talk, then `fatal` in the step that submitted
    --mode die-at N     exits 3 on reading the N-th step, answering nothing
    --mode hang-hello   never answers hello
    --mode garbage      answers hello with a line that is not a frame
    --mode fatal-at N   reports `fatal` on the N-th step and exits 1
    --mode handback     every --every-th step is handed back, its cause cycling budget, content, disconnected,
                        stale and its consult number the step's ordinal (the host journals both)
    --mode vote-late    every step is handed back until a `vote` has been offered in three of them; in the next one that
                        offers it, the yes vote is submitted, and nothing is handed back from then on (ARC-407)
    --mode take ACT     every --every-th step that offers ACT complete, without a target, the first such offer is taken as
                        it is offered
    --latency S         wall seconds slept before each step that submits is done (a model's latency)
    --stall S           wall seconds slept before reading every --stall-every-th step (a slow child)
    --cursor ID         the cursor `ready` reports for every seat (default: none)
    --log FILE          every frame received, one per line (the facts the child was shown)
"""

from __future__ import annotations

import argparse
import json
import sys
import time

CAUSES = ("budget", "content", "disconnected", "stale")
"""The four fallback classes of a handback (lockstep version 2), in the order `--mode handback` cycles them."""


def main() -> int:
    parser = argparse.ArgumentParser()
    parser.add_argument("--mode", default="quiet")
    parser.add_argument("--at", type=int, default=0)
    parser.add_argument("--every", type=int, default=100)
    parser.add_argument("--latency", type=float, default=0.0)
    parser.add_argument("--stall", type=float, default=0.0)
    parser.add_argument("--stall-every", type=int, default=500)
    parser.add_argument("--cursor", default=None)
    parser.add_argument("--log", default=None)
    arguments, rest = parser.parse_known_args()
    mode = arguments.mode
    act = rest.pop(0) if mode == "take" else None
    nth = int(rest[0]) if rest else arguments.at
    # Bytes both ways, UTF-8 and LF exactly, as the frames are: a text stream would use the platform's encoding and
    # line endings (cp1252 and CRLF on Windows).
    out = sys.stdout.buffer
    stdin = sys.stdin.buffer
    log = open(arguments.log, "a", encoding="utf-8") if arguments.log else None  # noqa: SIM115

    def send(frame: dict[str, object]) -> None:
        out.write(
            (
                json.dumps(frame, separators=(",", ":"), ensure_ascii=False) + "\n"
            ).encode("utf-8")
        )
        out.flush()

    def read() -> dict[str, object] | None:
        line = stdin.readline().decode("utf-8")
        if not line:
            return None
        if log is not None:
            log.write(line)
            log.flush()
        return json.loads(line)

    hello = read()
    if hello is None or hello.get("t") != "hello":
        return 4
    if mode == "hang-hello":
        time.sleep(3_600)
        return 5
    if mode == "garbage":
        out.write(b"I am thinking about it...\n")
        out.flush()
        stdin.readline()
        return 0
    seats = [seat["seat"] for seat in hello["seats"]]  # type: ignore[index]
    send(
        {
            "t": "ready",
            "version": hello["version"],
            "cursors": dict.fromkeys(seats, arguments.cursor),
        }
    )
    steps = 0
    ballots = 0
    offers = 0
    while True:
        if arguments.stall and steps % arguments.stall_every == 1:
            time.sleep(arguments.stall)
        frame = read()
        if frame is None:
            return 6
        if frame["t"] == "bye":
            return 0
        steps += 1
        seat = frame["seat"]
        if mode == "die-at" and steps == nth:
            return 3
        if mode == "fatal-at" and steps == nth:
            send(
                {
                    "t": "fatal",
                    "seat": seat,
                    "reason": "the stub's model is unavailable",
                }
            )
            return 1
        submits = 0
        if mode == "vote-late":
            observation = frame["observation"]
            offered = [
                offer
                for offer in observation["affordances"]  # type: ignore[index]
                if offer["action_type"] == "vote"
                and offer["available"]
                and offer["payload"]["choice"] == "yes"
            ]
            ballots += 1 if offered else 0
            if offered and ballots == 4:
                send(
                    {
                        "t": "submit",
                        "seat": seat,
                        "request": {
                            "actor": observation["observer"],  # type: ignore[index]
                            "action_type": "vote",
                            "target": None,
                            "payload": {
                                "action_type": "vote",
                                "payload": offered[0]["payload"],
                            },
                            "actor_location": None,
                        },
                    }
                )
                answer = read()
                if answer is None or answer.get("t") != "answer":
                    return 7
        if mode == "take":
            observation = frame["observation"]
            offered = [
                offer
                for offer in observation["affordances"]  # type: ignore[index]
                if offer["action_type"] == act
                and offer["available"]
                and offer["target"] is None
                and offer.get("payload") is not None
            ]
            offers += 1 if offered else 0
            if offered and offers % arguments.every == 0:
                send(
                    {
                        "t": "submit",
                        "seat": seat,
                        "request": {
                            "actor": observation["observer"],  # type: ignore[index]
                            "action_type": act,
                            "target": None,
                            "payload": {
                                "action_type": act,
                                "payload": offered[0]["payload"],
                            },
                            "actor_location": None,
                        },
                    }
                )
                answer = read()
                if answer is None or answer.get("t") != "answer":
                    return 7
        # `six` looks at every step: the run stops at its first submitting step, so any step that offers `talk`
        # serves, and which steps do is the world's (residents' initiatives), not a property of this script.
        if (mode == "six" or steps % arguments.every == 0) and mode in (
            "talk",
            "twice",
            "six",
            "impostor",
            "talk-then-fatal",
        ):
            observation = frame["observation"]
            targets = sorted(
                offer["target"]
                for offer in observation["affordances"]  # type: ignore[index]
                if offer["action_type"] == "talk"
                and offer["available"]
                and offer["target"]
            )
            times = {
                "talk": 1,
                "twice": 2,
                "six": 6,
                "impostor": 1,
                "talk-then-fatal": 1,
            }[mode]
            for n in range(times if targets else 0):
                asked: dict[str, object] = {"utterance": f"stub line {steps}.{n}"}
                action = "talk"
                if mode == "twice" and n == 1:
                    action, asked = "invite", {"kind": "coffee"}
                send(
                    {
                        "t": "submit",
                        "seat": seat,
                        "request": {
                            "actor": targets[0]
                            if mode == "impostor"
                            else observation["observer"],  # type: ignore[index]
                            "action_type": action,
                            "target": targets[0],
                            "payload": {
                                "action_type": action,
                                "payload": asked,
                            },
                            "actor_location": None,
                        },
                    }
                )
                answer = read()
                if answer is None or answer.get("t") != "answer":
                    return 7
                submits += 1
        if submits and mode == "talk-then-fatal":
            send(
                {
                    "t": "fatal",
                    "seat": seat,
                    "reason": "the stub's model failed after a submit",
                }
            )
            return 1
        if submits and arguments.latency:
            time.sleep(arguments.latency)
        handback = None
        if mode == "handback" and (steps - 1) % arguments.every == 0:
            handed = (steps - 1) // arguments.every
            handback = {"cause": CAUSES[handed % len(CAUSES)], "consult": steps}
        if mode == "vote-late" and ballots < 4:
            handback = {"cause": "budget", "consult": steps}
        send({"t": "done", "seat": seat, "handback": handback})


if __name__ == "__main__":
    raise SystemExit(main())
