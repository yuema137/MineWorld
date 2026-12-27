"""usage: make.py DIR. Copy Market Town with `motivation` added, and write the three decision lists."""
import shutil, pathlib
import sys
W=pathlib.Path(__file__).resolve().parents[5]
D=pathlib.Path(sys.argv[1]); D.mkdir(parents=True,exist_ok=True)
T=D/'market-town'
if T.exists(): shutil.rmtree(T)
shutil.copytree(W/'worlds/market-town',T)
f=T/'world.yaml'; s=f.read_text(); a="  - home\n\n# The packs this world configures"
assert s.count(a)==1; f.write_text(s.replace(a,"  - home\n  - motivation\n\n# The packs this world configures"))
(D/'drive.yaml').write_text('''# Every seat on `drive`. The defaults, with this town's word for a food shop (`store`) beside the usual two.
models:
  drive:
    parameters:
      choice:
        serves:
          food: [eat, drink, { buy: { nourishes: true } }, { walk-to: { shop: open, tags: [cafe, grocery, store] } }]
default: drive
''')
shutil.copy(W/'cognition/motivated/examples/social-cafe-all-motivated.yaml',D/'motivated.yaml')
shutil.copy(W/'worlds/market-town/decisions.yaml',D/'rule.yaml')

D3=D/'three'
if D3.exists(): shutil.rmtree(D3)
shutil.copytree(T,D3/'market-town'); n=D3/'market-town/configure/needs.yaml'; t=n.read_text()
a="    tiredness_per_hour: 60\n    rest_per_hour: 125\n"; assert a in t
n.write_text(t.replace(a,"    tiredness_model: three-process\n"))

# The same town with one trait: `ei` spread evenly over the eleven, chosen by hand, no claim about any population.
import re
for base,name in((T,'traits'),(D3/'market-town','traits3')):
    X=D/name
    if X.exists(): shutil.rmtree(X)
    shutil.copytree(base,X/'market-town'); w=X/'market-town/world.yaml'; s=w.read_text()
    s=s.replace("  - home\n  - motivation\n","  - home\n  - attributes\n  - motivation\n"); assert "\nconfigure:\n" in s
    s=s.replace("\nconfigure:\n","\nrequires:\n  traits-mbti: \"^1\"\n\nconfigure:\n  - motivation\n"); assert s.count("\nrequires:")==1
    w.write_text(s); shutil.copy(W/'cognition/drive/tests/worlds/pair-town/configure/motivation.yaml',X/'market-town/configure/motivation.yaml')
    who=['alice','bob','carol','dev','erin','felix','grace','hana','ivan','visitor','wanderer']; order=[5,0,8,3,10,1,6,9,2,7,4]
    for p,o in zip(who,order):
        f=X/f'market-town/people/{p}.yaml'; t=f.read_text(); assert "\nattributes:" not in t
        f.write_text(t.rstrip()+f"\n\nattributes: {{ traits-mbti.ei: {(o-5)/5} }}\n")

# The town of the second run: `traits3`, and whoever cannot keep awake falls asleep where they are (PS-1).
X=D/'town2'
if X.exists(): shutil.rmtree(X)
shutil.copytree(D/'traits3',X); n=X/'market-town/configure/needs.yaml'; t=n.read_text(); a="    tiredness_model: three-process\n"; assert t.count(a)==1
n.write_text(t.replace(a,a+"    overcome_from_kss_tenths: 95\n"))

(D/'run.sh').write_text(f"""# usage: sh run.sh, in this directory. WORLDS, SEEDS and ARMS narrow it.
for w in ${{WORLDS:-town2}}; do for seed in ${{SEEDS:-1 2 3}}; do for arm in ${{ARMS:-drive rule motivated}}; do
  case $w in linear) d=market-town;; *) d=$w/market-town;; esac
  o=$w-$arm-$seed; rm -rf "$o"
  {W}/target/debug/mineworld run $d --packs {W}/entities --headless --seed $seed --days ${{DAYS:-3}} --decisions $arm.yaml --save $o > $o.txt 2>&1; echo "$o rc=$?"
done; done; done
""")
