# shelves.py WORLD : item 28's switch in a copy of a town, as the acceptance runs set it: the memory pack, goods seen, and the hour each shop's sign names for new goods
import pathlib,sys
d=pathlib.Path(sys.argv[1])
def edit(f,a,b):
    p=d/f; s=p.read_text(); assert s.count(a)==1,(f,a,s.count(a)); p.write_text(s.replace(a,b))
edit("world.yaml","\n  - home\n","\n  - home\n  - recollection\n")
edit("configure/economy.yaml","\nprice_modifiers:","\ngoods_seen: on\nprice_modifiers:")
for o,t in(("cafe-company","14:00"),("corner-store","13:00"),("station-news","12:00")): edit(f"organizations/{o}.yaml","\n    hours: ",f'\n    goods_at: ["{t}"]\n    hours: ')
