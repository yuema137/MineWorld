//! A process that never registered what closes people's senses refuses to install sleep, by name (`ARC-408`; T11):
//! without the line of the installed set, sleepers would go on learning everything around them in silence. Its own test
//! binary: the catalog is written once per process.

use mineworld_kernel::World;
use mineworld_presence::PresenceSystem;
use mineworld_sleep::SleepSystem;

#[test]
#[should_panic(expected = "register_closers")]
fn sleep_refuses_to_install_when_the_catalog_does_not_name_it() {
    mineworld_presence::register_closers(Vec::new());
    let mut world = World::new();
    world.install(PresenceSystem).expect("presence installs");
    let _ = world.install(SleepSystem);
}
