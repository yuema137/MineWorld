//! Units used by the portion (`ARC-375`; `pr-fe-d-eat-by-portion.md` §3.3, D-E2, inventory's part),
//! through the kernel's real dispatch: a unit opens on its first portion and leaves holdings with its
//! last, in the same reduction; an opened unit is never moved or used whole while intact units still
//! are; capacity is unchanged; and the owner refuses a `portion-used` stated past its constructor.

mod support;

use mineworld_contracts::{
    ActionResult, Causation, Component, EntityId, Event, ItemId, Rejection, Visibility,
};
use mineworld_inventory::{
    InventorySystem, OpenedUnits, PERSON_CAPACITY, PortionUsed, Portions, UNIT_OPENED,
    admit_consumption, admit_transfer, can_take, consume, intact, transfer, use_portion,
};
use mineworld_kernel::{Dispatched, KernelError, SystemIdentity};
use support::{Bite, Change, Pass, Town, Way, begun_with_workshop, bite, change, pass, state};

fn owned(pairs: &[(&str, u32)]) -> Vec<(String, u32)> {
    pairs.iter().map(|(k, n)| ((*k).to_owned(), *n)).collect()
}

fn accepted(done: &Dispatched) {
    assert!(
        matches!(done.result(), ActionResult::Accepted { .. }),
        "{:?}",
        done.result()
    );
}

/// What the action was refused with at validation.
fn rejected(done: &Dispatched) -> Rejection {
    match done.result() {
        ActionResult::Rejected(reason) => reason.clone(),
        other => panic!("expected a rejection, got {other:?}"),
    }
}

fn opened(town: &Town, holder: &str) -> Vec<(u32, u32)> {
    town.world
        .read()
        .component::<OpenedUnits>(town.id(holder))
        .map(|units| {
            units
                .opened()
                .iter()
                .map(|o| (o.left().get(), o.of().get()))
                .collect()
        })
        .unwrap_or_default()
}

fn honest(holder: EntityId, item: ItemId, of: u32) -> Bite {
    Bite {
        holder,
        item,
        of,
        forged_left: None,
    }
}

/// A coffee divided into three: the first portion opens a unit (left 2), the count stays 2 and the
/// opened unit is disclosed to Alice alone; the third portion's fact says 0 left and the unit leaves
/// holdings in the same reduction, with no `opened-units` left behind.
#[test]
fn a_unit_opens_on_its_first_portion_and_leaves_with_its_last() {
    let mut town = begun_with_workshop();
    let (alice, coffee) = (town.id("alice"), town.item("coffee"));
    let mut lefts = Vec::new();
    for id in 1..=3 {
        let done = bite(&mut town.world, alice, &honest(alice, coffee, 3), id).expect("answers");
        accepted(&done);
        let facts: Vec<PortionUsed> = done
            .events()
            .iter()
            .filter(|fact| *fact.event_type() == PortionUsed::EVENT_TYPE)
            .map(|fact| {
                assert_eq!(*fact.visibility(), Visibility::Participants);
                assert_eq!(fact.participants(), &[alice], "the holder alone");
                assert!(matches!(fact.caused_by(), Causation::Action(_)));
                serde_json::from_slice(fact.payload().payload_for::<PortionUsed>().expect("one"))
                    .expect("decodes")
            })
            .collect();
        assert_eq!(facts.len(), 1, "one fact per portion");
        lefts.push(facts[0].left());
        if id == 1 {
            assert_eq!(town.holdings("alice"), owned(&[("coffee", 2), ("tea", 1)]));
            assert_eq!(opened(&town, "alice"), [(2, 3)]);
            assert_eq!(intact(&town.world.read(), alice, coffee), 1);
            let told = |observer: &str, subject| {
                town.observation(observer).entity(subject).map(|entity| {
                    entity
                        .components()
                        .iter()
                        .filter(|r| *r.component_type() == OpenedUnits::COMPONENT_TYPE)
                        .count()
                })
            };
            assert_eq!(
                told("alice", alice),
                Some(1),
                "Alice is told her opened unit"
            );
            assert_eq!(told("bob", alice), Some(0), "Bob is not");
        }
    }
    assert_eq!(lefts, [2, 1, 0]);
    assert_eq!(town.holdings("alice"), owned(&[("coffee", 1), ("tea", 1)]));
    assert!(
        town.world.read().component::<OpenedUnits>(alice).is_none(),
        "nothing open: no opened-units"
    );
}

/// D-E2: with one coffee opened and one intact, Alice may give one and use one whole, never two; with
/// only the opened one, a give and a whole use are refused `inventory-unit-opened`, and her opened
/// unit still takes a hand.
#[test]
fn an_opened_unit_never_moves_or_is_used_whole_and_still_takes_a_hand() {
    let mut town = begun_with_workshop();
    let (alice, bob, coffee) = (town.id("alice"), town.id("bob"), town.item("coffee"));
    accepted(&bite(&mut town.world, alice, &honest(alice, coffee, 3), 1).expect("answers"));
    let opened_code = Rejection::System {
        code: UNIT_OPENED,
        detail: Some("an opened unit stays with its holder until it is used up".to_owned()),
    };
    let give = |count| Pass {
        to: bob,
        item: coffee,
        count,
        forged: false,
    };
    let refused = pass(&mut town.world, alice, &give(2), 2).expect("answers");
    assert_eq!(rejected(&refused), opened_code, "two counted, one intact");
    let whole = |count| Change {
        holder: alice,
        item: coffee,
        count,
        way: Way::UseUp,
        forged: false,
    };
    let refused = change(&mut town.world, alice, &whole(2), 3).expect("answers");
    assert_eq!(rejected(&refused), opened_code);
    let refused = pass(&mut town.world, alice, &give(3), 4).expect("answers");
    assert_eq!(
        rejected(&refused),
        Rejection::PreconditionFailed,
        "more than held at all"
    );

    accepted(&pass(&mut town.world, alice, &give(1), 5).expect("answers"));
    assert_eq!(town.holdings("alice"), owned(&[("coffee", 1), ("tea", 1)]));
    assert_eq!(opened(&town, "alice"), [(2, 3)], "the opened one stayed");
    let refused = pass(&mut town.world, alice, &give(1), 6).expect("answers");
    assert_eq!(
        rejected(&refused),
        opened_code,
        "only the opened one is left"
    );
    let refused = change(&mut town.world, alice, &whole(1), 7).expect("answers");
    assert_eq!(rejected(&refused), opened_code);

    let read = town.world.read();
    let held = 2; // the opened coffee and the tea
    assert!(can_take(&read, alice, PERSON_CAPACITY - held));
    assert!(
        !can_take(&read, alice, PERSON_CAPACITY - held + 1),
        "the opened unit takes a hand"
    );
}

/// The owner decides (`ARC-26`): a `portion-used` stated past the constructor is refused at reduction
/// and writes nothing when its `left` is not what inventory computes, its `of` differs from the opened
/// unit's, it divides into fewer than two, or the holder is an organization or holds none; the
/// constructor refuses the same, and an honest forged fact is reduced (the positive control).
#[test]
fn a_portion_stated_past_the_constructor_is_refused_by_the_owner() {
    let mut town = begun_with_workshop();
    let (alice, bob, kiosk) = (town.id("alice"), town.id("bob"), town.id("kiosk"));
    let (apple, coffee, tea) = (town.item("apple"), town.item("coffee"), town.item("tea"));
    accepted(&bite(&mut town.world, alice, &honest(alice, coffee, 3), 1).expect("answers"));
    let forged = |holder, item, of, left| Bite {
        holder,
        item,
        of,
        forged_left: Some(left),
    };
    let cases = [
        (
            "a wrong left on an opened unit",
            forged(alice, coffee, 3, 0),
        ),
        (
            "a different of than the opened unit's",
            forged(alice, coffee, 4, 3),
        ),
        ("fewer than two portions", forged(alice, tea, 1, 0)),
        ("a wrong left when opening", forged(alice, tea, 3, 1)),
        ("an organization", forged(kiosk, apple, 3, 2)),
        ("none held", forged(bob, coffee, 3, 2)),
    ];
    for (id, (what, request)) in cases.into_iter().enumerate() {
        let before = state(&town.world);
        let id = u64::try_from(id).expect("small") + 2;
        match bite(&mut town.world, alice, &request, id) {
            Err(KernelError::FactRefusedByOwner {
                system,
                event_type,
                reason,
            }) => {
                assert_eq!(system, InventorySystem::ID, "{what}");
                assert_eq!(event_type, PortionUsed::EVENT_TYPE, "{what}");
                assert_eq!(reason, Rejection::PreconditionFailed, "{what}");
            }
            other => panic!("{what}: the owner must refuse, got {other:?}"),
        }
        assert_eq!(state(&town.world), before, "{what}: nothing written");
    }
    let read = town.world.read();
    for (holder, item, of) in [
        (alice, coffee, 4),
        (alice, tea, 1),
        (kiosk, apple, 3),
        (bob, coffee, 3),
    ] {
        let of = Portions::new(of).expect("in range");
        assert_eq!(
            use_portion(&read, holder, item, of).expect_err("the constructor refuses it too"),
            Rejection::PreconditionFailed
        );
    }
    accepted(&bite(&mut town.world, alice, &forged(alice, coffee, 3, 1), 20).expect("answers"));
    assert_eq!(
        opened(&town, "alice"),
        [(1, 3)],
        "an honest forged fact reduces"
    );
}

/// Inventory's own rule, asked directly and at reduction (`ARC-375`): with only an opened coffee,
/// `admit_transfer`, `transfer`, `admit_consumption` and `consume` refuse `inventory-unit-opened`, and an
/// `items-transferred` of it stated past the constructor is refused by the owner and writes nothing; with
/// an intact coffee beside it, one moves and two do not. Checked here so inventory's tests, not only a
/// mover's, catch a rule that forgets the opened unit.
#[test]
fn admit_transfer_refuses_to_move_an_opened_unit() {
    let mut town = begun_with_workshop();
    let (alice, bob, coffee) = (town.id("alice"), town.id("bob"), town.item("coffee"));
    let opened_code = Rejection::System {
        code: UNIT_OPENED,
        detail: Some("an opened unit stays with its holder until it is used up".to_owned()),
    };
    accepted(&bite(&mut town.world, alice, &honest(alice, coffee, 3), 1).expect("answers"));
    {
        let read = town.world.read();
        assert_eq!(
            admit_transfer(&read, alice, bob, coffee, 1),
            Ok(()),
            "one intact"
        );
        assert_eq!(
            admit_transfer(&read, alice, bob, coffee, 2),
            Err(opened_code.clone())
        );
        assert_eq!(
            admit_consumption(&read, alice, coffee, 2),
            Err(opened_code.clone())
        );
    }
    accepted(
        &pass(
            &mut town.world,
            alice,
            &Pass {
                to: bob,
                item: coffee,
                count: 1,
                forged: false,
            },
            2,
        )
        .expect("answers"),
    );
    {
        let read = town.world.read();
        assert_eq!(
            admit_transfer(&read, alice, bob, coffee, 1),
            Err(opened_code.clone())
        );
        assert_eq!(
            transfer(&read, alice, bob, coffee, 1).expect_err("the constructor refuses it"),
            opened_code
        );
        assert_eq!(
            admit_consumption(&read, alice, coffee, 1),
            Err(opened_code.clone())
        );
        assert_eq!(
            consume(&read, alice, coffee, 1).expect_err("the constructor refuses it"),
            opened_code
        );
    }
    let before = state(&town.world);
    match pass(
        &mut town.world,
        alice,
        &Pass {
            to: bob,
            item: coffee,
            count: 1,
            forged: true,
        },
        3,
    ) {
        Err(KernelError::FactRefusedByOwner { system, reason, .. }) => {
            assert_eq!(system, InventorySystem::ID);
            assert_eq!(reason, opened_code, "refused at reduction too");
        }
        other => panic!("the owner must refuse a forged move of the opened unit, got {other:?}"),
    }
    assert_eq!(state(&town.world), before, "nothing written");
}
