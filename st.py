import pathlib
p = pathlib.Path("tools/cli/tests/station_visit.rs"); s = p.read_text()
a = 'for town in towns() {\n        let save = fresh(&format!("station-visit-'
assert s.count(a) == 1
s = s.replace(a, 'for town in towns().into_iter().filter(|t| std::env::var("TOWN").map_or(true, |w| w == *t)) {\n        let save = fresh(&format!("station-visit-')
i = s.index("fn run_town("); j = s.index('"7",', i)
s = s[:j] + '&seed,' + s[j+4:]
s = s[:i] + s[i:].replace("let (days, path) = (", 'let seed = std::env::var("SEED").unwrap();\n    let (days, path) = (', 1)
p.write_text(s)
