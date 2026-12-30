import sys
arm=sys.argv[1]
def ed(p,a,b):
    s=open(p).read(); assert s.count(a)==1,(p,s.count(a)); open(p,"w").write(s.replace(a,b))
if arm=="near": ed("cognition/rule-controller/src/fetch.rs",".or_else(|| nearest_with(observation, &food, &held).map(|way| way.place))","")
if arm=="walk": ed("cognition/rule-controller/src/commute.rs","    if crate::needs::own(observation).is_none() {\n        return place;\n    }\n    if let Some((obliged","    if crate::needs::own(observation).is_none() || observation.at().seconds() >= 0 {\n        return place;\n    }\n    if let Some((obliged")
p="tools/cli/tests/needs_town.rs"; s=open(p).read(); i=s.index("fn the_towns_sleep_at_night_and_eat_at_meal_times"); h,t=s[:i],s[i:]
a="for (world, seats) in WORLDS {\n        for seed in [1, 7, 42] {"; assert a in t
t=t.replace(a,"for (world, seats) in WORLDS.into_iter().take(1) {\n        for seed in 1..=12 {",1)
a='println!("{what}: {numbers:?}");'; assert a in t
t=t.replace(a,a+' println!("HOURS {what}: {:?} ATUS {:?}", measured.by_hour, atus_eating());',1); open(p,"w").write(h+t)
