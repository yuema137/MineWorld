p="presentation/mineworld-default/3D/depictions/lakeside.yaml"; s=open(p).read()
a='"height": {"ramp": {"from_mm": [[0, 6000], [30000, 6000]], "from_m": 0.0, "to_mm": [[0, 20000], [30000, 20000]], "to_m": 0.6}}'
assert s.count(a)==1; open(p,"w").write(s.replace(a,'"height": {"flat_m": 0.0}'))
