"""How long an answer needs to be (`pr-da-words-and-act.md` §4). Reads recorded decision calls; no model call.

Usage: python3 answer_length.py CASSETTE...

An answer cut at the limit shows only a lower bound, so its full length is estimated: what it had written, plus the rest of the
recall it was cut inside at the length a finished recall has (the 90th percentile). Further recalls it might have added are not
seen, so the estimate is still low. The two-part form is estimated by adding the tokens of its extra keys (`EXTRA`)."""

import json
import sys
from collections import Counter

EXTRA = 17
"""`"talk": "say"` beside `"act": "attempt"`, and `"minutes": null`: 38 characters at 2.4 characters a token, rounded up."""


def at(values, share):
    ordered = sorted(values)
    return ordered[min(len(ordered) - 1, int(share * len(ordered)))]


def main(paths):
    finished, cut, recalls, count = [], [], [], Counter()
    for path in paths:
        with open(path, encoding="utf-8") as lines:
            for line in lines:
                row = json.loads(line)
                if "completion" not in row or row["request"]["purpose"] != "decide":
                    continue
                answer, text = row["completion"], row["completion"]["text"]
                tokens = answer["usage"]["output_tokens"]
                count[answer["finish"]] += 1
                if answer["finish"] == "length":
                    cut.append((tokens, text))
                    continue
                finished.append(tokens)
                head, found, tail = text.partition('"recalls"')
                number = tail.count('"quote"')
                if found and number:
                    recalls.append(tokens * len(tail) / len(text) / number)
    usual = at(recalls, 0.9)
    full = list(finished)
    for tokens, text in cut:
        _, found, tail = text.partition('"recalls"')
        begun = tail.rpartition('{"fact"')[2] if found else ""
        full.append(tokens + max(0.0, usual - tokens * len(begun) / len(text)) if found else tokens + usual)
    print(dict(count))
    print("one recall, tokens: median %.0f, 90 %% %.0f" % (at(recalls, 0.5), usual))
    print("finished answers: median %d, 99 %% %d" % (at(finished, 0.5), at(finished, 0.99)))
    for limit in (256, 320, 384, 448, 512):
        now = sum(value > limit for value in full) / len(full)
        two = sum(value + EXTRA > limit for value in full) / len(full)
        print(f"limit {limit}: over it now {now:.1%}, in the two-part form {two:.1%}")


if __name__ == "__main__":
    main(sys.argv[1:])
