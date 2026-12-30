import subprocess
from pathlib import Path
N=Path("systems/needs/src"); W,Y,R,P,Z=N/"watch.rs",N/"system.rs",N/"rested.rs",N/"sleepiness.rs",Path("systems/sleep/src/system.rs")
T=["cargo","test","--locked","--no-fail-fast","-p","mineworld-consumption","-p","mineworld-needs"]
M=[("time of day left out",N/"component.rs","let moment = self.moment_in_either_mode(now, parameters, now)?;\n        Some(three_process::homeo","let moment = self.moment_in_either_mode(now, parameters, now)?;\n        let moment = three_process::Moment { instant: i64::from(moment.peak_minute) * 60, ..moment };\n        Some(three_process::homeo"),
("first hour left out",W,"now.seconds() - tiredness.at().seconds() >= first_sleep","now.seconds() - tiredness.at().seconds() >= first_sleep * 0"),
("level taken from the default",W,"i128::from(rested.wakes_from_milli)","i128::from(Rested::DEFAULT.wakes_from_milli)"),
("first hour taken from the default",W,"i64::from(rested.first_sleep_minutes) * MINUTE","i64::from(Rested::DEFAULT.first_sleep_minutes) * MINUTE"),
("watch parked asleep",Y,"let due = next_due(&needs, at, at, &parameters(&read, person));","let due = None;"),
("refractory after sleeping enough",Y,"matches!(reason, WokeReason::Alarm | WokeReason::Rested)","matches!(reason, WokeReason::Alarm)"),
 ("the published level as the limit",N/"rested.rs","let most = base.three_process.high_asymptote_milli;","let most = 14_300; let _ = base;"),
("just woken whenever inertia lifts",P,"self.kss_tenths >= first && self.alone_tenths < first","self.kss_tenths >= first && self.alone_tenths < self.kss_tenths"),
("word in every world",P,"tells_just_woken: parameters.rested.0.is_some()","tells_just_woken: true"),
("next change ignores the word",P,"if !self.tells_just_woken || band == 0 {","if self.kss_tenths > 0 {"),
("no watch without an overcome limit",W,"watching(parameters).is_some() || waking_rested(parameters).is_some()","watching(parameters).is_some()")]
def go(): return subprocess.run(T,capture_output=True,text=True)
r=go(); print("CONTROL","PASSES" if r.returncode==0 else "FAILS\n"+r.stdout[-6000:]+r.stderr[-3000:],flush=True); assert r.returncode==0
bad=0
for n,p,a,b in M:
    s=p.read_text(); assert s.count(a)==1,(n,s.count(a)); p.write_text(s.replace(a,b)); r=go(); p.write_text(s); o=r.stdout+r.stderr
    v="DOES NOT COMPILE" if "could not compile" in o else "caught" if r.returncode else "SURVIVED"; bad+=v!="caught"
    print("MUTANT",n,v,[l for l in o.splitlines() if l.startswith("test ") and l.endswith("FAILED")][:4],flush=True)
assert not bad
