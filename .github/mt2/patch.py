# the throwaway binary prints, at every walk a model asks for, how strongly the person wants food and company
p="tools/cli/src/run/consult.rs"; s=open(p).read()
a="        let id = ActionId::from_raw(begun.next_action);\n"; assert s.count(a)==1
s=s.replace(a,'''        if action == "walk-to" {
            let me = seen.entities().iter().find(|it| it.id() == self.observer);
            let motives = me.and_then(|me| me.components().iter().find(|it| it.component_type().as_str() == "motives")).map(|it| it.payload().clone()).unwrap_or_default();
            let band = |id: &str| motives["motives"].as_array().and_then(|it| it.iter().find(|it| it["id"] == id)).map_or(-1, |it| it["band"].as_i64().unwrap_or(-1));
            println!("WALK {} {} {} {} {}", self.at, self.observer.raw(), band("food"), band("company"), String::from_utf8_lossy(decided.payload().payload()));
        }
'''+a); open(p,"w").write(s)
s=open(p).read(); a="            tally.outlooks.saw(self.k, self.at, model.outlook(&asked));\n"; assert s.count(a)==1
s=s.replace(a,'''            for told in model.outlook(&asked) { println!("NOWHERE {} {} {:?}", self.at, self.observer.raw(), told.nowhere); }
'''+a); open(p,"w").write(s)
