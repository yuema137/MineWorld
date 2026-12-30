# town.py DEST CASE on|off cafe|nocafe : a test copy of Market Town; see 20261229-bars.md
import pathlib,re,shutil,sys
dest,case,switch,company=sys.argv[1:]; everybody=case.removeprefix("every") if case.startswith("every") else None
if everybody: case="plain"
d=pathlib.Path(dest)/"market-town"; shutil.rmtree(dest,ignore_errors=True); shutil.copytree("worlds/market-town",d)
def line(f,key,new):
    p=d/f; s=p.read_text(); n,k=re.subn(rf"(?m)^{key}.*$",lambda _:new,s); assert k==1,(f,key,k); p.write_text(n)
def edit(f,a,b):
    p=d/f; s=p.read_text(); assert s.count(a)==1,(f,a); p.write_text(s.replace(a,b))
if case!="plain":
    for who in("erin","felix"):
        line(f"people/{who}.yaml","holdings:","holdings: { flowers: 2, candle: 1, scarf: 1, pen: 1, umbrella: 1 }" if case=="full" else "holdings: { flowers: 1 }")
        if case in("cent","dollar"): line(f"people/{who}.yaml","economy:","economy: { wallet: %d }"%(1 if case=="cent" else 100))
if case in("cafeout","sold","refill"): line("organizations/cafe-company.yaml","holdings:","holdings: { coffee: 24, tea: 12 }")
if case in("sold","refill"): line("organizations/corner-store.yaml","holdings:","holdings: { soap: 2 }")
if case in("cafeout","sold"): line("people/alice.yaml","  produces:","  produces: { coffee: 12, tea: 6 }")
if case=="sold": line("people/felix.yaml","  produces:","  produces: { soap: 1 }")
edit("world.yaml","\n  - home\n","\n  - home\n  - motivation\n"+("  - recollection\n" if switch=="on" else ""))
if switch=="on":
    edit("configure/economy.yaml","\nprice_modifiers:","\ngoods_seen: on\nprice_modifiers:")
    for o,t in(("cafe-company","14:00"),("corner-store","13:00"),("station-news","12:00")): edit(f"organizations/{o}.yaml","\n    hours: ",f'\n    goods_at: ["{t}"]\n    hours: ')
kept="cafe, park" if company=="cafe" else "park"
(d/"decisions.yaml").write_text("""models:
  drive:
    parameters:
      choice:
        serves:
          company: [accept-invitation, join-group-activity, { invite: { kind: coffee } }, approach, { walk-to: { tags: [%s], shop: open, stay: true } }]
          food: [eat, drink, { pick-up: { nourishes: true } }, { buy: { nourishes: true } }, make-room, { walk-to: { shop: open, tags: [cafe, shop] } }]
  rule:
    parameters:
      needs: { chance_spend_permille: 0, wake_spread_minutes: 180 }
default: rule
assign:
  - { seat: erin, model: drive }
  - { seat: felix, model: drive }
"""%kept)
if everybody:
    p=d/"decisions.yaml"; s=p.read_text(); p.write_text(s[:s.index("default: rule")]+f"default: {everybody}\n")
