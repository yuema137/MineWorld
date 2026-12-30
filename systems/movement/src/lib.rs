//! Whether a person may walk where they ask, and which places open onto which.
//!
//! A **System Pack**. A world that installs it has walking in it; a world that does not answers
//! `move` with `ActionUnavailable` and is otherwise the same world (`AC-2`).
//!
//! ```text
//! owns        Passages            which places a place opens onto, and where the doorway is
//!             Walking             a walk in progress: where to, and the route the world planned
//!             Gait                a person's own walking speed, from their `gait:` section
//!             stride-clock        the Process that strides every walker once a world second
//!             movement-settings   the Process holding configure/movement.yaml's default speed
//! discloses   Passages, Walking   a place's doorways; a walker's destination, next waypoints, speed
//!             Ways                to a person about themself: doorway count and length of the way
//!                                 to each place they can reach — a lower bound
//!             Gait                to a person about themself: how fast they walk
//! provides    move                a stride within a place, or through a doorway into the next
//!             walk-to             go somewhere: plan the route, record the walk (ARC-75)
//! emits       passage-opened      the genesis fact that gives places their Passages
//!             movement-configured the world's walking speed (configure/movement.yaml, ARC-61)
//!             gait-declared       a person's own (the `gait:` section)
//!             arrived             presence's fact, built by presence's `arrivals` (ARC-26)
//!             stopped-short       presence's too, when a resolver ends a stride short (ARC-39)
//!             walk-started        a walk was recorded
//!             walk-ended          and ended: arrived, stalled, no-route, replaced or stopped
//! subscribes  passage-opened      so Passages is a projection of the log
//!             movement-configured, gait-declared   so the speeds are too
//!             arrived             a walker recorded at the walk's end ends the walk
//!             stopped-short       who stopped a walker, to plan round them
//! catalog     Wayfinder           the packs that plan routes through places they know (ARC-62)
//! depends on  presence            whose Presence says where a person is moving from
//! ```
//!
//! # Walking somewhere
//!
//! A walk is this pack's state, its route is the geometry owner's answer, and it takes world time
//! (`DECISIONS.md` `ARC-75`, `ARC-391`). `walk-to` plans the first leg — asking the registered
//! [`Wayfinder`]s, or going straight when none answers — and records [`Walking`]; from the next world
//! second the stride clock strides it once a second, at most the walker's [`walking_speed`] along it,
//! checked by the same rule as `move` and stated through presence's `arrivals`, so a walk is never a
//! way round that rule. Walking speed is a world rule — 1 340 mm/s by default (Weidmann 1993) — the
//! same in every host; nothing here reads the time scale.
//!
//! # Deciding, not recording
//!
//! The split with presence is by responsibility (`DECISIONS.md` `ARC-26`):
//!
//! ```text
//! PresenceSystem   owns where people are — Presence and present-in — and writes it only by
//!                  reducing `arrived`, whoever stated it; it can refuse a value its state may not
//!                  hold, and it never learns this pack exists
//! MovementSystem   decides whether a move is possible; states `arrived` through presence's
//!                  constructor; writes only Passages and Walking
//! ```
//!
//! So there is one spatial truth, and the dependency points one way: `movement → presence`. A
//! later travel system — a `Process` that takes simulated time between places that do not adjoin —
//! ends in the same `arrived`, reduced by the same owner, which is how walking across a room and
//! travelling between towns stay two scales of one spatial model (`ENGINEERING_RULES.md` §6).
//!
//! # What `move` checks
//!
//! Every distance is decided by the contract layer's one evaluator,
//! [`SpatialRequirement::evaluate`](mineworld_contracts::SpatialRequirement::evaluate), with the
//! destination or a doorway as the target: within a place, at most [`MAX_STRIDE`] from where the
//! person is; into another place, only through a [`Passage`], within a stride of the doorway on
//! both sides. A refusal is `TooFarAway`, decided here, on the server. [`MAX_STRIDE`] bounds one
//! request; how fast a person's own steps carry them is bounded by their reach (`reach.rs`,
//! `ARC-431`). Walls inside a place are not evaluated (`DD-7`), a stated limitation (`ARC-26`).

#![forbid(unsafe_code)]
#![warn(missing_docs)]

mod barred;
mod clock;
mod codec;

pub mod action;
pub mod component;
pub mod event;
pub mod gait;
mod reach;
mod settings;
pub mod system;
mod walk;
pub mod wayfinder;

pub use action::{
    DOORWAY_REACH, Destination, MAX_STRIDE, Move, PERSON_APPROACH, PERSON_REACH, REPLANS_MAX,
    STALL_PROGRESS, STALLS_MAX, TARGET_MOVED, WalkTo, move_offer_requirement, stride_requirement,
};
pub use barred::{Barred, DisclosedBarred, DisclosedWay, InTheWay, WayCleared};
pub use clock::StrideClock;
pub use component::{DISCLOSED_WAYS, Passage, Passages, Walking, Way, Ways};
pub use event::{Ended, PassageOpened, WalkEnded, WalkStarted, passage};
pub use gait::{
    DisclosedGait, Gait, GaitDeclared, WALKING_SPEED, WalkingSpeed, default_speed, walking_speed,
};
pub use reach::{Reach, TOO_FAST, fastest_pace};
pub use settings::{
    BarredCauses, BarredEntries, FastestToWalking, MovementConfiguration, MovementConfigured,
    NamedPlaces, ReachSeconds, SettingsProcess, ShiftMm, WaitsMax,
};
pub use system::{MovementSystem, NO_POINT, is_walking};
pub use walk::NO_ROUTE;
pub use wayfinder::{
    RouteAnswer, RouteAsk, Wayfinder, Waypoints, register_wayfinders, registered_wayfinders,
    require_wayfinder,
};
