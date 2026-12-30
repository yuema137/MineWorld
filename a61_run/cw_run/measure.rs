
/// Temporary, not committed.
#[test]
fn zz_measure() {
    let var = |name: &str| std::env::var(name).expect(name);
    let pack = pack_at(Path::new(&var("M_TOWN"))).expect("loads");
    let resolved = resolve(&pack, &DecisionArgs::default()).expect("resolves");
    let models: Vec<Option<Arc<dyn SeatModel>>> = (0..pack.seats().iter().count()).map(|k| Some(Arc::clone(resolved.drives(k).expect("a seat").model()))).collect();
    let until: i64 = var("M_UNTIL").parse().expect("a number");
    let lines = run_to(Path::new(&var("M_SAVE")), &pack, &models, pack.occasion_providers(), OFF, until).expect("runs");
    for line in lines { println!("line {line}"); }
}
