# one digest of every fact of a save but motivation's configured one
import sqlite3,sys,hashlib,json
h=hashlib.sha256(); n=0
for (f,) in sqlite3.connect(sys.argv[1]+"/world.sqlite").execute("select fact from facts order by event_id"):
    f=json.loads(f)
    if f["event_type"].startswith("motivation-interactions"): continue
    h.update(json.dumps(f,sort_keys=True).encode()); n+=1
print("DIGEST",sys.argv[3],sys.argv[2],n,h.hexdigest()[:16])
