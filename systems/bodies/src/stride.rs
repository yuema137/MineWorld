//! A stride within one place (step-11 SD-B6 with objects, SD-O9; the prototype's mode R′, §9.7).
//!
//! ```text
//! clear corridor (integers): people and objects' footprints   → exactly `to`
//! head-on bias (people only)
//! objects pushed:  walls-only reach W, contact reach B (people and objects), candidate,
//!                  nudge pass against the walls; the pushes of every arrival predicted —
//!                  accepted iff nothing jams, nothing is pushed twice, and the final state holds
//! objects solid:   otherwise the same with the objects as walls, and nothing pushed
//! verify V1–V4 on integers; degrade: blocked at first contact → halved ×8 → stay
//! ```

use mineworld_contracts::EntityId;

use crate::doorway::{GiveWay, give_way};
use crate::footprint::{Footprint, Placed};
use crate::geometry::{
    CHAIN_MAX, CLEARANCE, GAP, HALVINGS, NUDGE_MAX, NUDGED_MAX, PERSON_RADIUS, Point, Room, SNAP,
    TOLERANCE, at_least, closest_pair, distance2, first_met, head_on, no_longer_than, scaled_down,
    turned_right,
};
use crate::pace::Second;
use crate::push::Lay;
use crate::rapier::{Against, Scene, Touch};
use crate::resolve::{Answer, Degraded, Here, Objects, Outcome, Policy, Route, Waited};
use crate::route::Starts;

/// Everybody's position in one candidate result: the walker's and each displaced person's.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Candidate {
    pub(crate) walker: Point,
    /// Indexes into the others, with their new positions, in the order they were moved.
    pub(crate) displaced: Vec<(usize, Point)>,
}

impl Candidate {
    fn only(walker: Point) -> Self {
        Self {
            walker,
            displaced: Vec::new(),
        }
    }

    /// Every arrival of the emission list this candidate becomes, in its order: the walker's end,
    /// then each displaced person's.
    fn arrivals(&self) -> Vec<Point> {
        core::iter::once(self.walker)
            .chain(self.displaced.iter().map(|(_, at)| *at))
            .collect()
    }

    /// Everybody in the place where this candidate leaves them: the others, moved, and the walker.
    fn everyone(&self, others: &[(EntityId, Point)]) -> Vec<Point> {
        let mut points: Vec<Point> = others.iter().map(|(_, at)| *at).collect();
        for (index, at) in &self.displaced {
            points[*index] = *at;
        }
        points.push(self.walker);
        points
    }
}

/// One mode's sweeps and nudges: its candidate, and what the sweeps found.
struct Tried {
    candidate: Candidate,
    reach: Reach,
    nudge_failed: bool,
    generations: usize,
}

/// A stride within the place (step-11 SD-B6, SD-O9).
pub(crate) fn stride(
    here: &Here,
    walker: EntityId,
    start: Point,
    target: Point,
    policy: Policy,
) -> Answer {
    let (room, standing) = (&here.room, &here.standing);
    let me = here.index_of(walker);
    let others: Vec<(EntityId, Point)> = standing
        .iter()
        .copied()
        .filter(|(person, _)| *person != walker)
        .collect();
    let other_points: Vec<Point> = others.iter().map(|(_, at)| *at).collect();
    let lay = Lay::new(room, &here.objects);
    let laid = lay.footprints();
    let margin = PERSON_RADIUS.value() + GAP.value();
    if room.corridor_clear(start, target, &other_points)
        && laid
            .iter()
            .all(|footprint| footprint.clear_of_segment(start, target, margin))
    {
        return Answer::plain(target, Route::Clear);
    }

    // The head-on bias (step-11 SD-B10): a walker whose first person met stands within the band of
    // their line aims to their right instead — "keep right" — so that two walkers meeting head-on
    // pass rather than pushing each other straight back. Only the walker's own aim turns; nudges stay
    // straight away from their pusher.
    let asked = target.minus(start);
    let met = first_met(start, asked, &other_points)
        .filter(|(_, cross2)| policy.bias && head_on(asked, *cross2))
        .map(|(index, _)| others[index].0);
    let aim = match met {
        Some(_) => start.plus(turned_right(asked)),
        None => target,
    };

    let points: Vec<Point> = standing.iter().map(|(_, at)| *at).collect();
    let placed: Vec<Placed> = here.objects.iter().map(|(_, placed)| *placed).collect();
    let scene = Scene::build(room, &points, &placed);
    // The scene index of each other person: they keep their place in `standing`.
    let in_scene: Vec<usize> = (0..standing.len()).filter(|index| *index != me).collect();
    let desired = aim.minus(start);
    let fallback = if desired == Point::new(0, 0) {
        Point::new(1, 0)
    } else {
        desired
    };
    // SD-Z5 (FU-12c-1): a person the walker stands within the controller's offset of (2R + GAP) and
    // moves away from (d · (p − start) ≤ 0) is left out of the contact sweep, which would otherwise
    // stick on them. Verification still counts them, so the result never overlaps anybody.
    let behind: Vec<usize> = if policy.away_free {
        let offset = i64::from(2 * PERSON_RADIUS.value() + GAP.value());
        (0..standing.len())
            .filter(|index| *index != me)
            .filter(|index| {
                let p = points[*index].minus(start);
                distance2(points[*index], start) <= offset * offset
                    && i64::from(desired.x) * i64::from(p.x) + i64::from(desired.y) * i64::from(p.y)
                        <= 0
            })
            .collect()
    } else {
        Vec::new()
    };
    // ARC-333 R1: who yields to this stride. A walker moves (nudges or asks to give way) only people
    // who rank lower — no walk in progress, or a walk that started later (ties to the higher id);
    // a direct `move` ranks above nobody and below nobody, and nudges anyone (step-11 SD-B7). An
    // anchored person (`anchoring.rs`, SD-b-2) yields to nobody.
    let yields: Vec<bool> = (0..standing.len())
        .filter(|index| *index != me)
        .map(|index| {
            !here.anchored.get(index).copied().unwrap_or(false)
                && match (here.walking[me], here.walking[index]) {
                    (Some(rank), Some(other)) => other > rank,
                    _ => true,
                }
        })
        .collect();
    let starts = Starts::new(room, &placed);
    let attempt = |walls: Against| {
        let reach = reach(&scene, me, &behind, start, aim, walls);
        match nudge(
            &scene,
            &others,
            &in_scene,
            &yields,
            reach.candidate,
            fallback,
            walls,
        )
        .and_then(|nudged| nudged.startable(&others, &starts))
        {
            Ok(nudged) => Tried {
                candidate: Candidate {
                    walker: reach.candidate,
                    displaced: nudged.moved,
                },
                reach,
                nudge_failed: false,
                generations: nudged.generations,
            },
            Err(()) => Tried {
                candidate: Candidate::only(reach.blocked),
                reach,
                nudge_failed: true,
                generations: 0,
            },
        }
    };

    // SD-O9 step 6: the pushes every arrival of the list will make, predicted with the reactions'
    // own function; objects solid when they cannot all be made.
    let first = attempt(Against::Walls);
    let prediction = (!first.nudge_failed)
        .then(|| {
            lay.predict(
                &first.candidate.arrivals(),
                &first.candidate.everyone(&others),
            )
        })
        .flatten();
    let (tried, objects, after) = match prediction {
        Some(predicted) if !predicted.pushes.is_empty() => {
            let count = predicted.pushes.len();
            (first, Objects::Pushed(count), predicted.after)
        }
        Some(_) => (first, Objects::Untouched, laid.clone()),
        None if first.nudge_failed => (first, Objects::Untouched, laid.clone()),
        None => (
            attempt(Against::WallsAndObjects),
            Objects::Solid,
            laid.clone(),
        ),
    };

    let (mut result, mut degraded, mut objects) =
        if !policy.verify || verifies(room, &others, &tried.candidate, &after) {
            (tried.candidate.clone(), Degraded::No, objects)
        } else {
            let (result, degraded) = degrade(room, &others, start, tried.reach.blocked, &laid);
            (result, degraded, Objects::Untouched)
        };
    // ARC-330 R2, ARC-333 R1: a walker's stride that fell short of its target because people of lower
    // rank stand in its corridor — people with no walk in progress, and walkers whose walk started
    // later (or at the same instant, with a higher id) — asks them to give way before it settles for
    // less. Only a walker (a walk in progress) outranks anybody; a direct `move` does not.
    let room_made = here
        .second
        .as_ref()
        .filter(|second| second.wait > 0)
        .map(Second::room_made);
    let stands = room_made.is_some();
    let waited = if stands { Waited::ForRoom } else { Waited::No };
    if here.walking[me].is_some() && result.walker != target {
        let asides = laid
            .iter()
            .all(|footprint| footprint.clear_of_segment(start, target, margin))
            .then(|| give_way(here, me, &other_points, &yields, &laid, target));
        if let Some(GiveWay::KeptOff(index)) = asides {
            return kept_off(here, start, others[index].0);
        }
        if let Some(GiveWay::Steps(moved)) = asides {
            let candidate = Candidate {
                walker: if stands { start } else { target },
                displaced: moved,
            };
            if verifies(room, &others, &candidate, &laid) {
                return Answer {
                    reached: candidate.walker,
                    waits_until: room_made,
                    displaced: candidate
                        .displaced
                        .iter()
                        .map(|(index, at)| (others[*index].0, *at))
                        .collect(),
                    stopped_by: candidate
                        .displaced
                        .first()
                        .filter(|_| stands)
                        .map(|(index, _)| others[*index].0),
                    outcome: Outcome {
                        route: Route::GaveWay,
                        generations: 1,
                        nudged: candidate.displaced.len(),
                        nudge_failed: tried.nudge_failed,
                        degraded: Degraded::No,
                        biased: met.is_some(),
                        objects: Objects::Untouched,
                        waited,
                    },
                };
            }
        }
    }
    // ARC-427: whoever nudges somebody aside asks for room as well, and stands while they go.
    let nudged = result.displaced.first().map(|(index, _)| others[*index].0);
    if let (Some(second), Some(first)) = (here.second.as_ref().filter(|_| stands), nudged) {
        if !result.displaced.iter().all(|(_, at)| second.keeps_off(*at)) {
            return kept_off(here, start, first);
        }
        if let Some((standing_by, touched)) = beside(room, &others, &lay, start, &result) {
            let moved = standing_by.displaced.iter();
            return Answer {
                reached: start,
                displaced: moved.map(|(i, at)| (others[*i].0, *at)).collect(),
                stopped_by: Some(first),
                waits_until: room_made,
                outcome: Outcome {
                    route: Route::Swept,
                    generations: tried.generations,
                    nudged: result.displaced.len(),
                    nudge_failed: false,
                    degraded,
                    biased: met.is_some(),
                    objects: touched,
                    waited,
                },
            };
        }
        (result, degraded) = degrade(room, &others, start, tried.reach.blocked, &laid);
        objects = Objects::Untouched;
    }
    let generations = if result.displaced.is_empty() {
        0
    } else {
        tried.generations
    };
    let touched = |touch: Touch| match touch {
        Touch::Person(index) => standing[index].0,
        Touch::Object(index) => here.objects[index].0.entity_id(),
    };
    let stopped_by = if result.walker == target {
        None
    } else if result.walker == aim {
        // The bias turned a walker who then reached the turned aim: what turned them is the person
        // they met head-on.
        met
    } else if degraded == Degraded::No && !tried.nudge_failed && tried.reach.walls_stopped {
        // The walls-only reach ended the stride — or, objects solid, the object it ran into.
        tried.reach.walls_touched.map(touched)
    } else {
        tried.reach.touched.map(touched)
    };
    Answer {
        reached: result.walker,
        displaced: result
            .displaced
            .iter()
            .map(|(index, at)| (others[*index].0, *at))
            .collect(),
        stopped_by,
        waits_until: None,
        outcome: Outcome {
            route: Route::Swept,
            generations,
            nudged: result.displaced.len(),
            nudge_failed: tried.nudge_failed,
            degraded,
            biased: met.is_some(),
            objects,
            waited: Waited::No,
        },
    }
}

/// The walker stands because `by`, who is in the way, could only go where another walker waits to stride.
fn kept_off(here: &Here, start: Point, by: EntityId) -> Answer {
    let second = here
        .second
        .as_ref()
        .expect("only a paced stride is kept off");
    Answer::waiting(start, Some(by), second.next(), Waited::KeptOff)
}

/// `nudged` with the walker still at `start`: the people go where the nudges put them, and the pushes they make on
/// their own are predicted anew — or [`None`] when that is no valid state.
fn beside(
    room: &Room,
    others: &[(EntityId, Point)],
    lay: &Lay<'_>,
    start: Point,
    nudged: &Candidate,
) -> Option<(Candidate, Objects)> {
    let candidate = Candidate {
        walker: start,
        displaced: nudged.displaced.clone(),
    };
    let predicted = lay.predict(&candidate.arrivals(), &candidate.everyone(others))?;
    let objects = match predicted.pushes.len() {
        0 => Objects::Untouched,
        count => Objects::Pushed(count),
    };
    verifies(room, others, &candidate, &predicted.after).then_some((candidate, objects))
}

/// What the two sweeps of a stride say: where the walker would end before anybody is nudged, where it
/// stops if blocked, and what it touched.
struct Reach {
    /// R′ step 3's candidate: the walls-only reach W, or W cut `NUDGE_MAX` beyond contact.
    candidate: Point,
    /// Where a blocked walker stands: the contact reach B's first touch of a person or an object.
    blocked: Point,
    /// Whether the candidate is W itself — the walls (or, objects solid, an object) ended the stride.
    walls_stopped: bool,
    /// What W touched first: an object, when objects are solid; nothing otherwise.
    walls_touched: Option<Touch>,
    /// The first person or object the contact sweep touched.
    touched: Option<Touch>,
}

/// R′ steps 1–3 (step-11 §4.5.1): the walls-only reach W (against `walls`) and the contact reach B
/// (the fixed geometry, the people and the objects), each quantized, snapped to `target` within
/// [`SNAP`], and never longer than asked; then the candidate.
///
/// How far the walker gets with people solid is the contact sweep's end, sliding included — the
/// prototype's B, which the candidate rule measures. Where a blocked walker stops is where that sweep
/// first touched a person or an object, not where the controller's slide along its curve carried it
/// on to: a blocked walker ends at contact (step-11 §17.11, DB-4). The people at the scene indexes
/// `behind` are left out of the contact sweep (SD-Z5).
fn reach(
    scene: &Scene,
    me: usize,
    behind: &[usize],
    start: Point,
    target: Point,
    walls: Against,
) -> Reach {
    let desired = target.minus(start);
    let settle = |end: Point| {
        let snapped = if distance2(end, target) <= i64::from(SNAP.value()).pow(2) {
            target
        } else {
            end
        };
        no_longer_than(start, snapped, target)
    };
    let walled = scene.sweep(Some(me), start, desired, walls);
    let reached = settle(walled.end);
    let contact = scene.sweep_past(Some(me), start, desired, Against::Contact, behind);
    let swept = settle(contact.end);
    let (reach_walls, reach_contact) = (reached.minus(start).length(), swept.minus(start).length());
    let beyond = reach_contact + i64::from(NUDGE_MAX.value());
    let walls_stopped = reach_walls <= beyond;
    Reach {
        candidate: if walls_stopped {
            reached
        } else {
            start.plus(scaled_down(reached.minus(start), beyond, reach_walls))
        },
        blocked: contact.contact.map_or(swept, settle),
        walls_stopped,
        walls_touched: walled.touched,
        touched: contact.touched,
    }
}

/// Verify-then-degrade's fallbacks, after the resolved result failed verification (step-11 DC-8):
/// blocked at contact; then the advance along the blocked path halved, up to [`HALVINGS`] times;
/// then stay — each with the objects where they lay, so nothing is pushed. Staying is valid by
/// induction: the place as it stood passed the guard.
fn degrade(
    room: &Room,
    others: &[(EntityId, Point)],
    start: Point,
    blocked: Point,
    laid: &[Footprint],
) -> (Candidate, Degraded) {
    if verifies(room, others, &Candidate::only(blocked), laid) {
        return (Candidate::only(blocked), Degraded::Blocked);
    }
    let advance = blocked.minus(start);
    for k in 1..=HALVINGS {
        let walker = start.plus(Point::new(advance.x / (1 << k), advance.y / (1 << k)));
        if verifies(room, others, &Candidate::only(walker), laid) {
            return (Candidate::only(walker), Degraded::Halved(k));
        }
    }
    (Candidate::only(start), Degraded::Stayed)
}

/// V1–V4 on integers (step-11 SD-B6 step 6, SD-O9 step 7): every pair in the place at least
/// [`CLEARANCE`] apart; every moved centre inside the floor and out of every solid, to within
/// [`TOLERANCE`]; and no person overlapping any object's footprint as the objects will lie.
pub(crate) fn verifies(
    room: &Room,
    others: &[(EntityId, Point)],
    candidate: &Candidate,
    objects: &[Footprint],
) -> bool {
    let points = candidate.everyone(others);
    let clearance = i64::from(CLEARANCE.value());
    let apart =
        closest_pair(&points).is_none_or(|(_, _, distance2)| distance2 >= clearance * clearance);
    let margin = PERSON_RADIUS.value() - TOLERANCE.value();
    apart
        && room.admits(candidate.walker, margin)
        && candidate
            .displaced
            .iter()
            .all(|(_, at)| room.admits(*at, margin))
        && points
            .iter()
            .all(|person| objects.iter().all(|footprint| !footprint.under(*person)))
}

/// The people a nudge pass moved, in the order it moved them, and how many generations it took.
pub(crate) struct Nudged {
    pub(crate) moved: Vec<(usize, Point)>,
    pub(crate) generations: usize,
}

impl Nudged {
    /// This pass when every person it moved, from where they stood in `others` (the people the pass
    /// was given), lands where [`Starts`] lets them; otherwise the pass fails like any other, and the
    /// caller degrades to blocked at first contact: a nudge never leaves a body where no route can
    /// start, nor where no route leads back (Q-S34d1-3, F-Ni-3).
    pub(crate) fn startable(
        self,
        others: &[(EntityId, Point)],
        starts: &Starts<'_>,
    ) -> Result<Self, ()> {
        if self
            .moved
            .iter()
            .all(|(index, at)| starts.lands(others[*index].1, *at))
        {
            Ok(self)
        } else {
            Err(())
        }
    }
}

/// The nudge pass (step-11 SD-B7; QB-10, I-11). Generation 1's pusher is the arriving person at
/// `pusher`; generation g's pushers are the people moved in generation g − 1. In each generation, for
/// each pusher, every person not yet moved, in `EntityId` order, who is closer than two radii to it is
/// swept straight away from its centre — against `walls` — just far enough to stand two radii and a
/// gap from it. When two centres coincide, `fallback` gives the direction.
///
/// The pass fails if a nudge would exceed `NUDGE_MAX + GAP`, if the walls cut one more than [`SNAP`]
/// short, if more than [`NUDGED_MAX`] people would move, or if any pair is still closer than
/// [`CLEARANCE`] after [`CHAIN_MAX`] generations — or if a pusher would touch a person who does not
/// yield: `yields` is parallel to `others`, and a person who does not yield (an anchored person,
/// SD-b-2, or a walker of higher rank, `ARC-333` R1) is never moved, so the caller degrades to
/// blocked at first contact.
pub(crate) fn nudge(
    scene: &Scene,
    others: &[(EntityId, Point)],
    in_scene: &[usize],
    yields: &[bool],
    pusher: Point,
    fallback: Point,
    walls: Against,
) -> Result<Nudged, ()> {
    let touching = i64::from(2 * PERSON_RADIUS.value());
    let spacing = i64::from(2 * PERSON_RADIUS.value() + GAP.value());
    let longest = i64::from(NUDGE_MAX.value() + GAP.value());
    let mut now: Vec<Point> = others.iter().map(|(_, at)| *at).collect();
    let mut moved: Vec<(usize, Point)> = Vec::new();
    let mut frontier = vec![pusher];
    let mut generations = 0;
    for _ in 0..CHAIN_MAX {
        let mut next = Vec::new();
        for pushing in &frontier {
            for index in 0..others.len() {
                if moved.iter().any(|(done, _)| *done == index) {
                    continue;
                }
                let at = now[index];
                let between = distance2(at, *pushing);
                if between >= touching * touching {
                    continue;
                }
                if !yields[index] {
                    return Err(());
                }
                let needed = spacing - between.isqrt();
                if needed > longest {
                    return Err(());
                }
                let away = if between == 0 {
                    fallback
                } else {
                    at.minus(*pushing)
                };
                let by = at_least(away, needed);
                if distance2(by, Point::new(0, 0)) > longest * longest {
                    return Err(());
                }
                let swept = scene.sweep(Some(in_scene[index]), at, by, walls).end;
                let end = if distance2(swept, at.plus(by)) <= i64::from(SNAP.value()).pow(2) {
                    at.plus(by)
                } else {
                    swept
                };
                let travelled = end.minus(at).length();
                if travelled + i64::from(SNAP.value()) < by.length()
                    || distance2(end, at) > longest * longest
                {
                    return Err(());
                }
                now[index] = end;
                moved.push((index, end));
                next.push(end);
                if moved.len() > NUDGED_MAX {
                    return Err(());
                }
            }
        }
        if next.is_empty() {
            break;
        }
        generations += 1;
        frontier = next;
    }
    let mut everyone = now;
    everyone.push(pusher);
    let clearance = i64::from(CLEARANCE.value());
    if closest_pair(&everyone).is_some_and(|(_, _, distance2)| distance2 < clearance * clearance) {
        return Err(());
    }
    Ok(Nudged { moved, generations })
}
