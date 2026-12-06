//! A saved world stopped while a ballot is open, with some votes cast, then resumed, states exactly
//! what the uninterrupted world states: the provisions process, the ballot process and its tallies
//! all ride the save (`pr-gov-a-provisions.md` §3.1, C3).

mod support;

use mineworld_contracts::{ActionId, ActionIntent, ActionRecord, EventEnvelope, WorldTime};
use mineworld_governance::{BallotClosed, BallotId, Choice, Outcome, ProvisionEnacted, Vote};
use mineworld_persistence::{
    Creation, Durability, PersistenceBackend, PersistentWorld, SqliteBackend,
};
use mineworld_test_support::Scratch;
use mineworld_worldpack::WorldPack;
use support::{HOUR, file, of, pack};

const STOP: i64 = HOUR + 1_800;
const END: i64 = 4 * HOUR;

fn open(save: &Scratch) -> Box<dyn PersistenceBackend> {
    Box::new(SqliteBackend::open(save, Durability::ProcessCrash).expect("opens"))
}

fn vote(
    world: &mut PersistentWorld,
    pack: &WorldPack,
    who: &str,
    choice: Choice,
    at: i64,
    id: u64,
) {
    let assembled_ids = pack.assemble().expect("assembles").ids;
    let actor = assembled_ids[&mineworld_contracts::EntityKey::new(who).expect("a key")];
    let intent = ActionIntent::new(
        ActionId::from_raw(id),
        actor,
        ActionRecord::new::<Vote>(
            serde_json::to_vec(&Vote::new(BallotId::FIRST, choice)).expect("encodes"),
        ),
        WorldTime::from_seconds(at),
    );
    let _ = world
        .advance_to(WorldTime::from_seconds(at))
        .expect("advances");
    let _ = world
        .dispatch(&intent, WorldTime::from_seconds(at))
        .expect("dispatch answers");
}

fn create(pack: &WorldPack, save: &Scratch) -> PersistentWorld {
    let assembled = pack.assemble().expect("assembles");
    let backend = SqliteBackend::create(save, Durability::ProcessCrash).expect("creates");
    PersistentWorld::create(
        Box::new(backend),
        assembled.world,
        Creation {
            instance: 0x5eed_0000_0000_0000_0000_0000_00b0_a110,
            pack: "governance-test".to_owned(),
            at: WorldTime::EPOCH,
            facts: assembled.facts,
        },
    )
    .expect("a save is created")
    .0
}

/// Ada and Bo vote before the stop, Cy after it; the ballot closes after the stop.
fn after_stop(world: &mut PersistentWorld, pack: &WorldPack) -> Vec<EventEnvelope> {
    vote(world, pack, "cy", Choice::No, STOP + 60, 3);
    world
        .advance_to(WorldTime::from_seconds(END))
        .expect("advances")
        .into_events()
}

#[test]
fn stopped_with_a_ballot_open_continues_as_uninterrupted() {
    let scratch = pack("gov-persisted", &file(3, 501, ""));
    let world_pack = WorldPack::read(scratch.path()).expect("reads");
    let before_stop = |world: &mut PersistentWorld| {
        vote(world, &world_pack, "ada", Choice::Yes, HOUR + 60, 1);
        vote(world, &world_pack, "bo", Choice::Yes, HOUR + 120, 2);
        let _ = world
            .advance_to(WorldTime::from_seconds(STOP))
            .expect("advances");
    };

    let straight_save = mineworld_test_support::scratch!(empty "gov-straight");
    let mut straight = create(&world_pack, &straight_save);
    before_stop(&mut straight);
    let straight_after = after_stop(&mut straight, &world_pack);

    let stopped_save = mineworld_test_support::scratch!(empty "gov-stopped");
    let mut first = create(&world_pack, &stopped_save);
    before_stop(&mut first);
    drop(first);
    let composed = world_pack.compose().expect("composes").world;
    let (mut second, _) = PersistentWorld::resume(open(&stopped_save), composed).expect("resumes");
    let resumed_after = after_stop(&mut second, &world_pack);

    let closings = of::<BallotClosed>(&resumed_after);
    assert_eq!(closings.len(), 1, "the ballot closed after the resume");
    assert_eq!(
        (
            closings[0].1.yes(),
            closings[0].1.no(),
            closings[0].1.outcome()
        ),
        (2, 1, Outcome::Passed),
        "the votes cast before the stop counted"
    );
    assert_eq!(of::<ProvisionEnacted>(&resumed_after).len(), 1);
    assert_eq!(
        serde_json::to_vec(&resumed_after).expect("encodes"),
        serde_json::to_vec(&straight_after).expect("encodes"),
        "the resumed world's facts after the stop are the uninterrupted world's, byte for byte"
    );
}
