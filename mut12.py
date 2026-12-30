import subprocess,pathlib
C="cognition/rule-controller/src/commute.rs"; P="cognition/rule-controller/src/paced.rs"
M=[("the default written into the code",C,"let spread = self.commute.departure_spread_minutes.unsigned_abs();","let spread = 30_u64;"),
("one offset for every part",C,"(day ^ part).cast_unsigned(),","0,"),
("one offset for everybody",C,"mix(self.seed ^ DEPARTURE_TAG, person.raw())","self.seed ^ DEPARTURE_TAG"),
("a punctual departure is later",C,"            - self.offset(observation.observer(), next.from)","            + self.offset(observation.observer(), next.from)"),
("whoever came early is called home",C,"        .saturating_add(departures.offset(observation.observer(), next.from))\n",""),
("a running shift is delayed",C,"            || on_shift_at(observation, agenda.place());","            || false;"),
("the shift never ends",C,"            && of_day(&job.until).is_some_and(|until| now < until)\n",""),
("nobody waits for their offset",P,"observation.at().seconds() < departures.sets_out_at(observation, agenda)","observation.at().seconds() < departures.sets_out_at(observation, agenda).min(0)"),
("setting out is a draw again",P,"            .filter(|_| !at_agenda)\n","            .filter(|_| !at_agenda && observation.at().seconds() % 3 != 0)\n")]
bad=0
for name,f,a,b in M:
    p=pathlib.Path(f); s=p.read_text(); assert s.count(a)==1,(name,s.count(a)); p.write_text(s.replace(a,b))
    out=""
    for c in ("cargo test -p mineworld-rule-controller --lib --no-fail-fast","cargo test -p mineworld-cli --test setting_out"):
        q=subprocess.run(c,shell=True,capture_output=True,text=True); out+=q.stdout+q.stderr
    p.write_text(s)
    f=[l for l in out.splitlines() if l.endswith("FAILED") and l.startswith("test ")]; e="error[" in out or "could not compile" in out
    print("MUT",name,"|","DOES NOT COMPILE" if e else ("CAUGHT "+"; ".join(x[5:-11] for x in f) if f else "NOT CAUGHT"),flush=True)
