"""usage: regard.py SAVE...  Directed regard at the end, and how much of it refusals made."""
import sqlite3,json,sys,statistics as st
from collections import Counter
for save in sys.argv[1:]:
    c=Counter(); shown=None; no=yes=0; r=Counter(); n={}
    e=lambda v:int(v["entity"])
    for (b,) in sqlite3.connect(save+'/world.sqlite').execute("select fact from facts order by event_id"):
        f=json.loads(b);k=f["event_type"]
        if k not in("relationship-changed","invitation-declined","invitation-accepted","named"): continue
        p=json.loads(bytes(f["payload"]["payload"]))
        if k=="named": n[e(p["person"])]=p["name"].split()[0]
        elif k=="relationship-changed":
            if shown is None: shown=p; print(save,p)
            c[json.dumps(p.get("level") or p.get("to") or "")]+=1
        elif k=="invitation-declined": r[e(p["inviter"]),e(p["invitee"])]-=30; no+=1
        else:
            for a,b2 in((p["inviter"],p["invitee"]),(p["invitee"],p["inviter"])): r[e(a),e(b2)]+=50
            yes+=1
    v=sorted(r.values()); print("declined",no,"accepted",yes,"| directed pairs touched",len(v),"negative",sum(x<0 for x in v),"lowest",[(n[a],n[b],x) for (a,b),x in sorted(r.items(),key=lambda i:i[1])[:3]],"median",st.median(v)); print("levels reached",dict(c))
