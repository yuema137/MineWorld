from pathlib import Path
p=Path("tools/cli/src/run/occasion_tests.rs"); s=p.read_text(); a="Seed::new(1)"; assert s.count(a)==1
p.write_text(s.replace(a,'Seed::new(std::env::var("M_SEED").map_or(1, |it| it.parse().expect("a number")))'))
