"""A stand-in for the model, on this machine only: no key, no money.   standin.py PORT_FILE WORLD LAST_DAY_WITH_MEALS
It answers by the request's own schema and page, drawn from the request's bytes, so the same page gets the same answer. It eats only near 08:00, 13:00 and
19:00 and stops for good after LAST_DAY_WITH_MEALS: first usual meal times form, then hunger has to come back by itself. It says nothing about people.
Late, or when it can hardly stay awake, it walks home if it has a home. It goes to bed without a word, gives each act a reason that names what the act is about, and sometimes takes leave of the one it talks with."""
import hashlib, json, random, re, sys
from http.server import BaseHTTPRequestHandler, ThreadingHTTPServer
from pathlib import Path


def foods(world):
    out = set()
    for p in sorted((world / "items").glob("*.yaml")):
        t = p.read_text(encoding="utf-8")
        gives = re.search(r"^needs:.*?nourishment:.*?(?:energy_kcal|hunger):\s*(\d+)", t, re.S | re.M)
        name = re.search(r"^item:.*?\bname:\s*[\"']?([^,}\"'\n]+)", t, re.S | re.M)
        if gives and int(gives[1]) > 0 and name:
            out.add(name[1].strip())
    if not out:
        sys.exit(f"standin: no nourishing item found in {world}/items")
    return out


FOOD, LAST = "|".join(sorted(map(re.escape, foods(Path(sys.argv[2]))), key=len, reverse=True)), int(sys.argv[3])


def why(a, offers, r, home):
    """A reason of its own for each act, naming its thing, person or place: beside another act it is seen to be wrong."""
    if a["act"] == "sleep": return r.choice(["I am tired and my bed is here", "I want to be rested tomorrow"])
    if a["act"] == "go" and a["place"] == home: return "I want to go home to bed"
    if a["act"] == "go": return f"I want to {r.choice(['look in at', 'spend a while at'])} {a['place']}"
    w = offers.get(a["offer"], "")
    if m := re.match(r"(eat|drink) one (.+)", w): return f"it is time for a meal and I like {m[2]}"
    if m := re.match(r"buy one (.+?) for ", w): return f"I want {m[1]} for my next meal"
    if m := re.match(r"give one (.+) to (.+)", w): return f"I think {m[2]} can use the {m[1]}"
    return "I have made up my mind about this vote" if w.startswith("vote ") else "it is what I meant to do today"


def answer(body):
    text = "\n".join(m["content"] for m in body["messages"] if m["role"] == "user"); p = body["output_config"]["format"]["schema"]["properties"]
    r = random.Random(hashlib.sha256(text.encode()).digest()); a = {k: [] if k == "recalls" else "" if k == "words" else None for k in p}
    line = lambda name: (m := re.search(rf"^{name}: (.+)$", text, re.M)) and m[1]
    day = max(map(int, re.findall(r"^Day (\d+)", text, re.M)), default=1); now = line("Now"); hour = int(now[-5:-3]) if now else 12
    offers = [(int(n), w) for n, w in re.findall(r"^\s*(\d+)[.:)] (.*)$", text, re.M)]; those = lambda what: [n for n, w in offers if re.match(what, w)]
    near = line("I can talk to"); near = near and re.split(r"[,(;]", near)[0].strip(); acts = p["act"]["enum"] if "act" in p else []
    places = [re.sub(r" \(.*", "", x) for x in re.split(r", (?![^(]*\))", line("Places I can walk to") or "") if x]
    left = re.search(r"^My food energy: (\d+)", text, re.M); left = int(left[1]) if left else 2000
    eat, buy, give, vote = those(rf"(eat|drink) one (?:{FOOD})"), those(rf"buy one (?:{FOOD})"), those("give one"), those("vote ")
    meal = day <= LAST and hour in (7, 8, 12, 13, 18, 19); k = r.random(); night = hour >= 22 or hour < 5
    bed = night or bool(re.search("Sleepiness: (fighting|struggling)", line("How I feel") or ""))
    home = re.sub(r" \(.*", "", line("My home") or "")
    talk = near and near != "nobody" and (night or r.random() < .4)
    if "act" in p:
        if bed and "sleep" in acts: a["act"], a["minutes"] = "sleep", 420
        elif bed and home in places and "go" in acts: a["act"], a["place"] = "go", home
        elif vote: a["act"], a["offer"] = "attempt", r.choice(vote)
        elif meal and eat and k < .7: a["act"], a["offer"] = "attempt", r.choice(eat)
        elif day <= LAST and buy and not eat and left < 1700 and k < .8: a["act"], a["offer"] = "attempt", r.choice(buy)
        elif give and talk and k < .1: a["act"], a["offer"] = "attempt", r.choice(give)
        elif places and "go" in acts and k > .6: a["act"], a["place"] = "go", r.choice(places)
        else: a["act"] = "nothing"
    talk = talk and a.get("act") != "sleep"
    if "talk" in p: a["talk"] = "say" if talk else "none"
    elif talk and a["act"] == "nothing" and "say" in acts: a["act"] = "say"
    else: talk = False
    ends = [w.split(" with ", 1)[1].strip() for _, w in offers if w.startswith("end-conversation with ")]
    leave = "end" in p.get("talk", {}).get("enum", ()) and ends and a.get("act") != "sleep" and r.random() < .15
    if leave: a["talk"], a["to"], a["words"] = "end", r.choice(ends), r.choice(["Goodbye.", ""])
    elif talk: a["to"], a["words"] = near, "Good night." if night else r.choice(["Good to see you here.", "How is your day?"])
    if "why" in p and a["act"] != "nothing": a["why"] = why(a, dict(offers), r, home if bed else None)
    if a.get("offer") and "amount" in p: a["amount"] = 1
    return a


class H(BaseHTTPRequestHandler):
    protocol_version = "HTTP/1.1"

    def do_POST(self):
        body = json.loads(self.rfile.read(int(self.headers["Content-Length"])))
        out = json.dumps({"type": "message", "role": "assistant", "content": [{"type": "text", "text": json.dumps(answer(body))}], "stop_reason": "end_turn", "usage": {"input_tokens": 0, "output_tokens": 0}}).encode()
        self.send_response(200); self.send_header("Content-Type", "application/json"); self.send_header("Content-Length", str(len(out))); self.end_headers(); self.wfile.write(out)

    def log_message(self, *a): pass


if __name__ == "__main__":
    s = ThreadingHTTPServer(("127.0.0.1", 0), H); Path(sys.argv[1]).write_text(str(s.server_port)); s.serve_forever()
