//! The values a `motivated` consult is decided with: the calibrated and authored curves, the base weights,
//! the role tags and the scalar knobs (`pr-dl-b-motivated.md` §5.4, §6, SD-DLb-9).
//!
//! Built once and held by the model; a consult only reads it. The ATUS curves are derived here from the
//! committed table, and the authored curves are the defaults stated in §5.4 (fixed before any run, R-S24-2).

use std::collections::BTreeMap;

use mineworld_attributes_model::{QualifiedId, ValueSlug};
use mineworld_contracts::Tag;
use mineworld_rule_controller::commute::Commute;
use mineworld_rule_controller::governance::GovernancePolicy;
use mineworld_rule_controller::needs::USUAL_SLEEP_MINUTES;
use mineworld_rule_controller::price::Pricing;
use mineworld_rule_controller::ready::ReadyForBed;
use schemars::JsonSchema;
use serde::Serialize;

use mineworld_decision::PerHour;

use crate::curve::Curve;
use crate::curves::{CurveSet, TABLE, Table, from_a3};
use crate::two_process;

/// The initiative gate's rate (`ARC-392`, D-b-12): the discretionary choices are offered once per 900 s consult
/// before the gate, every consult, so read as a rate that is one per 900 world seconds (4 per world hour). At the
/// 900 s pace the gate is always open and `motivated` decides as before; the busiest consult gap it allows is 900 s.
pub const INITIATIVE: PerHour = PerHour::per_consult(100, 900);

/// The base weight of each kind of choice, per mille (§5.4).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, JsonSchema)]
// Each option may be omitted from `base`; an omitted option keeps its default.
#[schemars(extend("required" = Vec::<&str>::new()))]
pub struct Base {
    /// Head for my agenda's place.
    #[schemars(range(min = 0, max = 1_000))]
    pub agenda: u32,
    /// Do nothing.
    #[schemars(range(min = 0, max = 1_000))]
    pub stay: u32,
    /// Greet somebody.
    #[schemars(range(min = 0, max = 1_000))]
    pub greet: u32,
    /// Walk to somebody.
    #[schemars(range(min = 0, max = 1_000))]
    pub approach: u32,
    /// Invite somebody to an activity.
    #[schemars(range(min = 0, max = 1_000))]
    pub invite: u32,
    /// Join somebody's activity.
    #[schemars(range(min = 0, max = 1_000))]
    pub join: u32,
    /// Leave my activity.
    #[schemars(range(min = 0, max = 1_000))]
    pub leave: u32,
    /// Walk through a doorway.
    #[schemars(range(min = 0, max = 1_000))]
    pub door: u32,
    /// Attempt a complete affordance the world offers that is not food (`eat` weighs food offers).
    #[schemars(range(min = 0, max = 1_000))]
    pub offered: u32,
    /// Attempt a food offer the world makes — an `eat`, `drink` or `buy` of a kind my `needs` says nourishes
    /// me — scored by the eating hour and my hunger (#600, F-Nc3-1). Any other buy is `offered`.
    #[schemars(range(min = 0, max = 1_000))]
    pub eat: u32,
    /// Wander to a point nearby.
    #[schemars(range(min = 0, max = 1_000))]
    pub wander: u32,
    /// Set out for a punctual next part of my day (`ARC-282`).
    #[schemars(range(min = 0, max = 1_000))]
    pub commute: u32,
    /// Penalize a late member of staff, as a manager (`ARC-287`).
    #[schemars(range(min = 0, max = 1_000))]
    pub penalize: u32,
    /// Go to sleep where the world allows it, in a world with `needs` (`ARC-286`).
    #[schemars(range(min = 0, max = 1_000))]
    pub sleep: u32,
    /// Sit on a free seat within reach, in a world with `posture` (S34-d1 SD-d-4): a way of staying.
    #[schemars(range(min = 0, max = 1_000))]
    pub sit: u32,
    /// Walk to a free seat out of reach, in a world with `posture` (S34-d1 SD-d-4): a short walk.
    #[serde(rename = "seek-seat")]
    #[schemars(range(min = 0, max = 1_000))]
    pub seek_seat: u32,
    /// Stay seated where my day keeps me, in a world with `posture` (S34-d1, Q-S34d1-2): by default the
    /// same weight as `sit` (the operator's ruling, 2026-11-27), and a decision list may set it apart.
    #[serde(rename = "stay-seated")]
    #[schemars(range(min = 0, max = 1_000))]
    pub stay_seated: u32,
    /// Vote on an open ballot by my stance, in a world with `governance` (`ARC-380`): the yes or no is the
    /// stance's; this weight makes a seat vote promptly.
    // Left out of the canonical encoding at its default, so a decision list that does not set it digests as
    // before (`ARC-380`).
    #[serde(skip_serializing_if = "is_default_vote")]
    #[schemars(range(min = 0, max = 1_000))]
    pub vote: u32,
}

/// The tags that make a place a role (§5.4): the first role whose tags intersect a place's tags names it.
/// Each role lists at most eight tags (SD-DLb-7).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, JsonSchema)]
// Each role may be omitted from `roles`; an omitted role keeps its default.
#[schemars(extend("required" = Vec::<&str>::new()))]
pub struct Roles {
    /// Places a person sleeps in.
    #[schemars(with = "Vec<String>", length(max = 8))]
    pub home: Vec<Tag>,
    /// Places a person eats in.
    #[schemars(with = "Vec<String>", length(max = 8))]
    pub eat: Vec<Tag>,
    /// Places a person works in.
    #[schemars(with = "Vec<String>", length(max = 8))]
    pub work: Vec<Tag>,
    /// Places a person shops in.
    #[schemars(with = "Vec<String>", length(max = 8))]
    pub shop: Vec<Tag>,
    /// Places a person is outdoors in.
    #[schemars(with = "Vec<String>", length(max = 8))]
    pub outdoor: Vec<Tag>,
}

/// Every curve a consideration reads.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Curves {
    /// The ATUS-derived set, `atus-a3-2025`.
    pub atus: CurveSet,
    /// Hours since I last had contact with anybody, to how much I want company.
    pub loneliness: Curve,
    /// My familiarity with somebody (0 … 1 000), to a score.
    pub familiarity: Curve,
    /// My regard for somebody (−1 000 … 1 000), to a score.
    pub regard: Curve,
    /// How far through my agenda slot I am (‰), to a score.
    pub lateness: Curve,
    /// Minutes since I joined my activity, to a score.
    pub activity_age: Curve,
    /// The urgency of setting out for a punctual next part (‰), to the commute's score (`ARC-282`).
    pub departure: Curve,
    /// The same urgency, to how readily I take up small talk: the inverse of `departure`.
    pub unhurried: Curve,
    /// How many times within the window a member of staff was late, to how readily a manager
    /// penalizes them (`ARC-287`).
    pub strictness: Curve,
    /// My hunger (0 … 1 000), to how much eating appeals (`ARC-286`).
    pub hungry: Curve,
    /// The inverse: my hunger, to how little eating appeals after a meal.
    pub sated: Curve,
    /// My tiredness (0 … 1 000), to how much sleep appeals.
    pub tired: Curve,
    /// The inverse of `tired`: defined and overridable, carried by no choice since the operator's ruling of
    /// 2026-12-06 (#686), when small talk's `wakeful` became `1 000 − pressure`, as `tired` gave way to
    /// `pressure` for sleep (SD-Nc3-2).
    pub wakeful: Curve,
    /// The minute of the day (0 … 1 439), to the tiredness at which sleep appeals then: the two-process
    /// model's upper threshold `H(t)` (`pr-s35-nc3` SD-Nc3-1).
    pub sleep_from: Curve,
    /// The minute of the day, to the tiredness at which a sleeper wakes then: the lower threshold `L(t)`.
    pub wake_at: Curve,
    /// My tiredness less `sleep_from` now (−1 000 … 1 000), to how much sleep appeals (SD-Nc3-2).
    pub pressure: Curve,
}

/// One `attributes` entry (S30-f §5.7): a choice of `option` carries the consideration `by` gives the
/// observer's own disclosed value of `attribute` — only when that value is disclosed and named in `by`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, JsonSchema)]
pub struct AttributeRule {
    /// A qualified attribute id, `<namespace>.<slug>`, of a `level` or `category` attribute. Its shape is
    /// checked; its existence is not (the decision list is decoded without a catalogue).
    pub attribute: String,
    /// The option whose choices it adjusts: one of `base`'s options.
    pub option: String,
    /// Per value slug, the consideration's value, per mille 0 … 1 000.
    pub by: BTreeMap<String, u32>,
    /// `attribute`, typed.
    #[serde(skip)]
    #[schemars(skip)]
    pub(crate) id: QualifiedId,
    /// `by`, typed.
    #[serde(skip)]
    #[schemars(skip)]
    pub(crate) values: BTreeMap<ValueSlug, u32>,
}

impl AttributeRule {
    /// The rule, its id and slugs checked.
    ///
    /// # Errors
    ///
    /// What is wrong with `attribute` or a slug of `by`.
    pub fn new(
        attribute: String,
        option: String,
        by: BTreeMap<String, u32>,
    ) -> Result<Self, String> {
        let id = QualifiedId::new(&attribute)
            .map_err(|error| format!("'{attribute}' is not a qualified attribute id: {error}"))?;
        let values = by
            .iter()
            .map(|(slug, value)| {
                ValueSlug::new(slug)
                    .map(|typed| (typed, *value))
                    .map_err(|error| format!("'{slug}' is not a value slug: {error}"))
            })
            .collect::<Result<_, String>>()?;
        Ok(Self {
            attribute,
            option,
            by,
            id,
            values,
        })
    }
}

/// The decision settings of one `motivated` model.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Settings {
    /// Out of 1 000: choices within this share of the best score form the band a draw chooses from.
    pub top_band: u32,
    /// The initiative gate's rate (`ARC-392`, D-b-12): [`INITIATIVE`].
    pub initiative: PerHour,
    /// How long, in minutes, a person keeps heading for the same door (the commitment window).
    pub commit_minutes: i64,
    /// Hours without contact at which loneliness reaches its top.
    pub social_need_hours: i64,
    /// The least chance, per mille, that an addressed person replies.
    pub reply_floor: u32,
    /// The base weight of each choice.
    pub base: Base,
    /// The role tags.
    pub roles: Roles,
    /// The curves.
    pub curves: Curves,
    /// When to set out for a punctual part of the day: `rule`'s policy block, shared (`ARC-282`).
    pub commute: Commute,
    /// The attribute considerations, in the order written (S30-f §5.7); none by default.
    pub attributes: Vec<AttributeRule>,
    /// The tiredness a door home adds before it reads `pressure` (SD-Nc3-2): one hour's rise at `needs`'
    /// default rate, so a person heads home about an hour before sleep would win.
    pub homeward: u16,
    /// How this seat prices what it sells and chooses what it buys: `rule`'s block, shared (`ARC-117`).
    pub pricing: Pricing,
    /// How the seat votes: `rule`'s block, a stance per provision (`ARC-380`).
    pub governance: GovernancePolicy,
    /// How long a sleep is meant to last where the body tells how sleepy a person is: `rule`'s setting (`ARC-425`).
    pub usual_sleep_minutes: u16,
    /// When a person is ready for bed there: `rule`'s block (`ARC-425`).
    pub ready_for_bed: ReadyForBed,
}

/// The default of [`Base::eat`] (#600, F-Nc3-1; the operator's ruling of 2026-12-05: at least 300).
///
/// A food offer scores `eat` × the `eating` hour × `hungry`, so `eat` sets how hungry a person must be,
/// and at which hours, before a food offer reaches the band of `stay` (300, cutoff 270). Measured on
/// Market Town with every seat `motivated` (seed 7, 3 days): at 300 people ate only at 12:00 and
/// 18:00–19:00, about two items a day, TV distance 672 ‰ from ATUS Table A-3's eating-and-drinking row;
/// at 400, 521 ‰ and no breakfast; at 500, 380 ‰, breakfast, lunch and dinner, about six items a day,
/// which is the town's sizing (2 160 hunger points a day); at 600 people also ate at 10:00, 14:00 and
/// 16:00. At 500 a food offer to a person below hunger 270 scores under 270 at every hour, so `stay` wins
/// over food when nobody is hungry.
pub const EAT: u32 = 500;

/// The default of [`Settings::homeward`]: `needs`' default `tiredness_per_hour`.
pub const HOMEWARD: u16 = 60;

impl Settings {
    /// The settings with every default of §5.4 and §6.
    ///
    /// # Panics
    ///
    /// Never for the committed table: the table is parsed and checked by this crate's tests.
    pub fn defaults() -> Self {
        let table = Table::parse(TABLE).expect("the committed ATUS table parses");
        Self::with_table(&table, 3)
    }

    /// The settings with `table` as the ATUS source and `social_need_hours` as loneliness's top.
    pub fn with_table(table: &Table, social_need_hours: i64) -> Self {
        Self {
            top_band: 100,
            initiative: INITIATIVE,
            commit_minutes: 180,
            social_need_hours,
            reply_floor: 250,
            base: Base {
                agenda: 900,
                stay: 300,
                // The operator's ruling of 2026-12-06 on F-DLb-5 (#686, "三件事都按照你的建议"): above `stay`'s
                // 300, so a social choice can out-score idling away from home, and `invite` beside `greet`.
                greet: 600,
                approach: 650,
                invite: 600,
                join: 100,
                leave: 150,
                door: 250,
                offered: 200,
                // The operator's ruling of 2026-12-05 on F-Nc3-1 (#600): at least `stay`'s 300, so a hungry
                // person at a mealtime reaches the band `stay` sets.
                eat: EAT,
                wander: 250,
                commute: 1_000,
                penalize: 600,
                sleep: 1_000,
                // Set once by the operator's ruling of 2026-11-27 on Q-S34d1-2 ("坐姿按推荐"): `sit` as
                // `sleep`, `seek-seat` above `approach`; `stay-seated` weighs as `sit`. Not tuned after.
                sit: 1_000,
                seek_seat: 400,
                stay_seated: 1_000,
                // `pr-gov-a-provisions.md` §3.4, fixed before any run: a seat votes promptly.
                vote: DEFAULT_VOTE,
            },
            roles: Roles {
                home: tags(&["residential"]),
                eat: tags(&["cafe"]),
                work: tags(&["office"]),
                shop: tags(&["shop"]),
                outdoor: tags(&["outdoor"]),
            },
            curves: Curves {
                atus: from_a3(table),
                loneliness: curve(&[(0, 200), (social_need_hours, 1_000)]),
                familiarity: curve(&[(0, 400), (1_000, 1_000)]),
                regard: curve(&[(-1_000, 0), (-200, 300), (0, 800), (1_000, 1_000)]),
                lateness: curve(&[(0, 600), (500, 900), (1_000, 1_000)]),
                activity_age: curve(&[(0, 50), (60, 300), (180, 1_000)]),
                departure: curve(&[(0, 0), (500, 700), (1_000, 1_000)]),
                unhurried: curve(&[(0, 1_000), (500, 300), (1_000, 0)]),
                strictness: curve(&[(1, 100), (2, 500), (3, 900)]),
                // Step-35 §6.3, fixed before any run (I-S35-7); `sated` and `wakeful` are the inverses.
                hungry: curve(&[(0, 100), (600, 800), (900, 1_000)]),
                sated: curve(&[(0, 900), (600, 200), (900, 0)]),
                tired: curve(&[(0, 0), (600, 700), (900, 1_000)]),
                wakeful: curve(&[(0, 1_000), (600, 300), (900, 0)]),
                sleep_from: two_process::DEFAULT.sleep_from(),
                wake_at: two_process::DEFAULT.wake_at(),
                pressure: curve(&[(-300, 0), (-100, 300), (0, 1_000)]),
            },
            homeward: HOMEWARD,
            commute: Commute::default(),
            attributes: Vec::new(),
            pricing: Pricing::DEFAULT,
            governance: GovernancePolicy::default(),
            usual_sleep_minutes: USUAL_SLEEP_MINUTES,
            ready_for_bed: ReadyForBed::default(),
        }
    }
}

fn tags(names: &[&str]) -> Vec<Tag> {
    names
        .iter()
        .map(|name| Tag::new(*name).expect("a shipped role tag is a valid tag"))
        .collect()
}

fn curve(points: &[(i64, u32)]) -> Curve {
    Curve::new(points.to_vec()).expect("an authored curve is a valid curve")
}

/// The default `vote` weight (`pr-gov-a-provisions.md` §3.4): a seat votes promptly.
pub const DEFAULT_VOTE: u32 = 1_000;

/// Whether `vote` is [`DEFAULT_VOTE`]: left out of the canonical encoding, so a decision list that does not
/// set it digests as before `ARC-380`.
fn is_default_vote(vote: &u32) -> bool {
    *vote == DEFAULT_VOTE
}
