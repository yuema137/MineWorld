"""unseal.py SAVE OUT: a copy of a save whose sealed facts are rows again, for the evidence scripts."""
import sqlite3,sys,subprocess,json,os
src,out=sys.argv[1:]; os.makedirs(out,exist_ok=True)
c=sqlite3.connect(f"file:{src}/world.sqlite?immutable=1",uri=True)
if os.path.exists(out+"/world.sqlite"): os.remove(out+"/world.sqlite")
d=sqlite3.connect(out+"/world.sqlite"); d.execute("create table facts(event_id integer primary key, fact)")
n=0
for (b,want) in c.execute("select facts,last_event_id-first_event_id+1 from sealed order by first_revision"):
    raw=subprocess.run(["zstd","-dc"],input=b,capture_output=True,check=True).stdout
    if len(sys.argv)>3: print(raw[:300]); break
    dec=json.JSONDecoder(); s=raw.decode("latin-1"); i=0
    items=[]
    while (i:=s.find("{",i))>=0:
        try: v,e=dec.raw_decode(s,i)
        except ValueError: i+=1; continue
        if isinstance(v,dict) and "event_type" in v: items.append(v); i=e
        else: i+=1
    d.executemany("insert into facts values(?,?)",[(n+k+1,json.dumps(f)) for k,f in enumerate(items)]); assert len(items)==want,(len(items),want); n+=want
d.executemany("insert into facts values(?,?)",c.execute("select event_id,fact from facts"))
d.commit(); print(out,d.execute("select count(*),min(event_id),max(event_id) from facts").fetchone())
