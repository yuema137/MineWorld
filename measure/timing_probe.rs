//! One-off measurement: what one second costs with 100 people walking in one room.
mod support;
use std::time::Instant;
use mineworld_contracts::ActionRecord;
use mineworld_movement::{Destination, WalkTo};
use support::{Plan, Yard, encode, shape};

#[test]
#[ignore = "a measurement"]
fn a_second_with_a_hundred_walkers() {
    for (floor, name) in [(40_000, "40 m"), (20_000, "20 m")] {
        let pitch = floor / 10;
        let people: Vec<(&'static str, (i32, i32))> = (0..100)
            .map(|n| {
                let key: &'static str = Box::leak(format!("p{n:03}").into_boxed_str());
                (key, (pitch / 2 + (n % 10) * pitch, pitch / 2 + (n / 10) * pitch))
            })
            .collect();
        let mut yard = Yard::new(&Plan::room(shape((0, 0, floor, floor), &[]), &people));
        let mut state = 42_u64;
        let mut times = Vec::new();
        for _ in 0..120 {
            for (who, _) in &people {
                if !yard.walking(who) {
                    let mut draw = || {
                        state = state.wrapping_mul(6_364_136_223_846_793_005).wrapping_add(1_442_695_040_888_963_407);
                        400 + i32::try_from((state >> 33) % u64::try_from(floor - 800).unwrap()).unwrap()
                    };
                    let to = yard.at("room", (draw(), draw()));
                    let _ = yard.submit(who, ActionRecord::new::<WalkTo>(encode(&WalkTo::new(Destination::Place(to)))));
                }
            }
            let begun = Instant::now();
            let _ = yard.tick();
            times.push(begun.elapsed().as_secs_f64() * 1000.0);
        }
        times.sort_by(f64::total_cmp);
        println!("TIMING {name}: median {:.1} ms, 95th {:.1} ms, longest {:.1} ms", times[60], times[113], times[119]);
    }
}
