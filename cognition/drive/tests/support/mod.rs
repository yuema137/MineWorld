//! Observations built by hand, each record as the world discloses it.
#![allow(dead_code, reason = "each test binary uses its own part")]

use mineworld_contracts::{
    ActionTypeId, Affordance, ComponentRecord, EntityId, EntityType, Location, Observation,
    PerceivedEntity, PlaceId, Rejection, RejectionCode, SpatialRequirement, Tag, Tags, WorldTime,
};
use mineworld_decision::{ModelParameters, Seed};
use mineworld_drive::{DriveParameters, decide};
use serde_json::{Value, json};

pub const ME: u64 = 3;
pub const BO: u64 = 4;
pub const CY: u64 = 5;
pub const HOME: u64 = 20;
pub const STREET: u64 = 30;
pub const CAFE: u64 = 31;
pub const STORE: u64 = 32;
pub const PARK: u64 = 33;
pub const SOUP: u64 = 10;
pub const TEA: u64 = 11;
/// Goods, three kinds.
pub const FLOWERS: u64 = 12;
pub const PEN: u64 = 13;
pub const SCARF: u64 = 14;
pub const SEED: Seed = Seed::new(7);

pub fn id(raw: u64) -> EntityId {
    EntityId::from_raw(raw)
}

pub fn place(raw: u64) -> PlaceId {
    PlaceId::new(id(raw), EntityType::Place).expect("a place")
}

fn typed(raw: u64, kind: &str) -> Value {
    json!({ "entity": raw.to_string(), "entity_type": kind })
}

/// An offer: act, target, complete payload, refusal.
pub type Offer = (&'static str, Option<u64>, Option<Value>, Option<Rejection>);

/// One moment of one person's day.
#[derive(Clone)]
pub struct Scene {
    pub at: i64,
    pub here: u64,
    /// Motive, band, and an intensity `drive` must not read.
    pub urges: Vec<(&'static str, u8, u16)>,
    /// Doorways: place, tags.
    pub doors: Vec<(u64, Vec<&'static str>)>,
    /// Places further off than a doorway, by `ways`: place, tags.
    pub far: Vec<(u64, Vec<&'static str>)>,
    /// The tags of the place I am in.
    pub tagged: &'static str,
    /// Shops: place, open, stocked kinds.
    pub shops: Vec<(u64, bool, Vec<u64>)>,
    pub people: Vec<u64>,
    /// What one of each kind takes from my hunger, as my own record lists it.
    pub kinds: Vec<(u64, u16)>,
    /// Records about somebody else.
    pub theirs: Vec<(u64, &'static str, u32, Value)>,
    pub offers: Vec<Offer>,
    /// Further records about me.
    pub mine: Vec<(&'static str, u32, Value)>,
    pub signs: Vec<(u64, Value)>,
    /// What I remember.
    pub rows: Vec<Value>,
}

impl Scene {
    pub fn at(here: u64) -> Self {
        Self {
            at: 86_400,
            here,
            urges: Vec::new(),
            doors: Vec::new(),
            far: Vec::new(),
            tagged: "here",
            shops: Vec::new(),
            people: Vec::new(),
            kinds: vec![(SOUP, 300), (TEA, 0)],
            theirs: Vec::new(),
            offers: vec![("walk-to", None, None, None)],
            mine: vec![("home", 1, json!({ "place": typed(HOME, "place") }))],
            signs: Vec::new(),
            rows: Vec::new(),
        }
    }

    pub fn urge(mut self, motive: &'static str, band: u8) -> Self {
        self.urges.push((motive, band, u16::from(band) * 300));
        self
    }

    pub fn door(mut self, to: u64, tags: &[&'static str]) -> Self {
        self.doors.push((to, tags.to_vec()));
        self
    }

    pub fn way(mut self, to: u64, tags: &[&'static str]) -> Self {
        self.far.push((to, tags.to_vec()));
        self
    }

    pub fn in_a(mut self, tag: &'static str) -> Self {
        self.tagged = tag;
        self
    }

    pub fn shop(mut self, at: u64, open: bool, stocked: &[u64]) -> Self {
        self.shops.push((at, open, stocked.to_vec()));
        self
    }

    pub fn offer(mut self, act: &'static str, target: Option<u64>) -> Self {
        self.offers.push((act, target, Some(json!({})), None));
        self
    }

    /// An offer whose payload the world leaves open.
    pub fn open_offer(mut self, act: &'static str, target: Option<u64>) -> Self {
        self.offers.push((act, target, None, None));
        self
    }

    /// Somebody here, too far off to invite.
    pub fn across_the_room(mut self, person: u64) -> Self {
        self.people.push(person);
        self.offers
            .push(("invite", Some(person), None, Some(Rejection::TooFarAway)));
        self
    }

    /// Something disclosed about somebody else here.
    pub fn about(mut self, person: u64, component: &'static str, payload: Value) -> Self {
        self.theirs.push((person, component, 1, payload));
        self
    }

    /// I walk up to `person`.
    pub fn walking_up_to(self, person: u64) -> Self {
        self.record(
            "walking",
            3,
            json!({ "destination": { "person": typed(person, "person") }, "next": [] }),
        )
    }

    pub fn refused(mut self, act: &'static str, target: Option<u64>) -> Self {
        self.offers
            .push((act, target, Some(json!({})), Some(Rejection::Busy)));
        self
    }

    pub fn item_offer(mut self, act: &'static str, item: u64) -> Self {
        let payload = json!({ "item": typed(item, "item"), "price": 5 });
        self.offers.push((act, None, Some(payload), None));
        self
    }

    /// What I hold: kind and count.
    pub fn holding(self, held: &[(u64, u32)]) -> Self {
        let held: Vec<Value> = held
            .iter()
            .map(|(item, count)| json!({ "item": typed(*item, "item"), "count": count }))
            .collect();
        self.record("holdings", 1, json!({ "held": held, "capacity": 6 }))
    }

    /// The sign of the shop `at`: hours as "HH:MM to HH:MM", and the goods times it announces.
    pub fn sign(mut self, at: u64, hours: &[(&str, &str)], goods_at: &[&str]) -> Self {
        let hours: Vec<Value> = hours
            .iter()
            .map(|(from, until)| json!({ "from": from, "until": until }))
            .collect();
        self.signs
            .push((at, json!({ "hours": hours, "goods_at": goods_at })));
        self
    }

    /// My last look at the shop `at`, at `instant` and taught by fact `look`: how many kinds there were, and the rows I still
    /// hold as (kind, price, the fact that taught it).
    pub fn looked(
        mut self,
        at: u64,
        instant: i64,
        look: u64,
        counted: u64,
        rows: &[(u64, u64, u64)],
    ) -> Self {
        let entity = |raw: u64| json!({ "entity": id(raw) });
        let row = |subject, slot: &str, key: Value, value, fact: u64| {
            json!({ "subject": subject, "slot": slot, "key": key, "value": value, "source": "witnessed",
                "first_at": 0, "last_at": instant, "days": 1, "cites": ["1", fact.to_string()] })
        };
        self.rows.push(row(
            entity(at),
            "economy.looked-at",
            Value::Null,
            counted,
            look,
        ));
        self.rows.extend(rows.iter().map(|(item, price, fact)| {
            row(
                entity(*item),
                "economy.on-sale-at",
                entity(at),
                *price,
                *fact,
            )
        }));
        self
    }

    pub fn purse(self, balance: u64) -> Self {
        self.record("wallet", 1, json!({ "balance": balance }))
    }

    /// An act on `item` that a system refuses with its own `code`.
    pub fn item_refused(mut self, act: &'static str, item: u64, code: &str) -> Self {
        let payload = json!({ "item": typed(item, "item"), "price": 5 });
        let code = RejectionCode::new(code).expect("a code");
        self.offers.push((
            act,
            None,
            Some(payload),
            Some(Rejection::System { code, detail: None }),
        ));
        self
    }

    pub fn record(mut self, component: &'static str, schema: u32, payload: Value) -> Self {
        self.mine.push((component, schema, payload));
        self
    }

    /// I invited `to`; `declined` or not answered yet.
    pub fn asked(self, to: u64, declined: bool) -> Self {
        let sent = json!({ "sent": [{
            "to": typed(to, "person"), "kind": "coffee", "at": 86_000, "until": 87_800, "declined": declined,
        }] });
        self.record("sent-invitations", 1, sent)
    }

    /// I walk to `to`.
    pub fn walking(self, to: u64) -> Self {
        let place = serde_json::to_value(Location::in_place(place(to))).expect("a location");
        self.record(
            "walking",
            3,
            json!({ "destination": { "place": place }, "next": [] }),
        )
    }

    /// I take part in an activity.
    pub fn taking_part(self) -> Self {
        self.record(
            "participation",
            1,
            json!({ "activity": "77", "kind": "coffee", "since": 86_000 }),
        )
    }

    pub fn build(&self) -> Observation<Value> {
        let here = Location::in_place(place(self.here));
        let leads_to: Vec<Value> = self
            .doors
            .iter()
            .map(|(to, tags)| {
                json!({ "to": typed(*to, "place"), "here": null, "there": null, "to_tags": tags })
            })
            .collect();
        let site = PerceivedEntity::new(id(self.here), EntityType::Place)
            .with_tags(Tags::new([Tag::new(self.tagged).expect("a tag")]))
            .with_components(vec![record(
                self.here,
                "passages",
                1,
                &json!({ "leads_to": leads_to }),
            )]);
        let motives: Vec<Value> = self
            .urges
            .iter()
            .map(|(motive, band, intensity)| {
                json!({ "id": motive, "form": "owned", "intensity": intensity, "band": band,
                    "bands": 4, "word": "w" })
            })
            .collect();
        let kinds: Vec<Value> = self
            .kinds
            .iter()
            .map(|(item, hunger)| json!({ "item": typed(*item, "item"), "hunger": hunger }))
            .collect();
        let shops: Vec<Value> = self
            .shops
            .iter()
            .map(|(at, open, stocked)| {
                let stocked: Vec<Value> = stocked.iter().map(|raw| typed(*raw, "item")).collect();
                let mut shop =
                    json!({ "place": typed(*at, "place"), "open": open, "stocked": stocked });
                if let Some((_, sign)) = self.signs.iter().find(|(of, _)| of == at) {
                    shop["sign"] = sign.clone();
                }
                shop
            })
            .collect();
        let mut mine = vec![
            record(
                ME,
                "motives",
                1,
                &json!({ "motives": motives, "in_contact": false, "felt": [] }),
            ),
            record(
                ME,
                "needs",
                3,
                &json!({ "hunger": 700, "tiredness": 0, "nourishment": [], "kinds": kinds }),
            ),
            record(ME, "shop-stock", 2, &json!({ "shops": shops })),
        ];
        if !self.rows.is_empty() {
            mine.push(record(ME, "recollection", 1, &json!({ "rows": self.rows })));
        }
        if !self.far.is_empty() {
            let ways: Vec<Value> = self
                .far
                .iter()
                .map(|(to, tags)| {
                    json!({ "place": typed(*to, "place"), "doors": 2, "length": 9_000, "tags": tags })
                })
                .collect();
            mine.push(record(ME, "ways", 1, &Value::from(ways)));
        }
        mine.extend(
            self.mine
                .iter()
                .map(|(component, schema, payload)| record(ME, component, *schema, payload)),
        );
        let mut entities = vec![
            site,
            PerceivedEntity::new(id(ME), EntityType::Person)
                .at(here)
                .with_components(mine),
        ];
        entities.extend(self.people.iter().map(|raw| {
            let known = self.theirs.iter().filter(|(who, ..)| who == raw);
            PerceivedEntity::new(id(*raw), EntityType::Person)
                .at(here)
                .with_components(
                    known
                        .map(|(who, component, schema, payload)| {
                            record(*who, component, *schema, payload)
                        })
                        .collect(),
                )
        }));
        let affordances = self
            .offers
            .iter()
            .map(|(act, target, payload, refusal)| {
                let act = ActionTypeId::new(*act).expect("an act");
                let target = target.map(id);
                let offer = match refusal {
                    None => Affordance::available(act, target, SpatialRequirement::NONE),
                    Some(refusal) => Affordance::unavailable(
                        act,
                        target,
                        SpatialRequirement::NONE,
                        refusal.clone(),
                    ),
                };
                match payload {
                    Some(payload) => offer.with_payload(payload.clone()),
                    None => offer,
                }
            })
            .collect();
        Observation::new(id(ME), WorldTime::from_seconds(self.at))
            .at_location(here)
            .perceiving(entities)
            .offering(affordances)
    }

    /// The act chosen with the default parameters: its type, and its target or the place walked to.
    pub fn chosen(&self) -> Option<(String, Option<u64>)> {
        self.chosen_with(&DriveParameters::default(), SEED)
    }

    /// The kind the chosen act names.
    pub fn item(&self) -> Option<u64> {
        self.item_with(SEED)
    }

    /// The same for the person's `seed`.
    pub fn item_with(&self, seed: Seed) -> Option<u64> {
        let request = decide(&DriveParameters::default(), seed, &self.build())?;
        let payload: Value = serde_json::from_slice(request.payload().payload()).ok()?;
        payload.pointer("/item/entity")?.as_str()?.parse().ok()
    }

    pub fn chosen_with(
        &self,
        parameters: &DriveParameters,
        seed: Seed,
    ) -> Option<(String, Option<u64>)> {
        let request = decide(parameters, seed, &self.build())?;
        let act = request.payload().action_type().as_str().to_owned();
        let to = request.target().map(EntityId::raw).or_else(|| {
            let payload: Value = serde_json::from_slice(request.payload().payload()).ok()?;
            let place = payload.pointer("/to/place/place/entity");
            let to = place.or_else(|| payload.pointer("/to/person/entity"))?;
            to.as_str()?.parse().ok()
        });
        Some((act, to))
    }
}

fn record(entity: u64, component: &str, schema: u32, payload: &Value) -> ComponentRecord<Value> {
    serde_json::from_value(
        json!({ "entity": entity.to_string(), "component_type": component,
        "schema_version": schema, "payload": payload }),
    )
    .expect("a record")
}

pub fn did(act: &str, to: Option<u64>) -> Option<(String, Option<u64>)> {
    Some((act.to_owned(), to))
}

/// The parameters `text` (JSON) writes, or the refusal and its line.
pub fn parameters(text: &str) -> Result<DriveParameters, (String, usize)> {
    let mut deserializer = serde_json::Deserializer::from_str(text);
    DriveParameters::decode(&mut deserializer).map_err(|error| (error.to_string(), error.line()))
}
