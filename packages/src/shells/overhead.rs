//! What a shell has overhead: a ceiling and its lamps (`docs/decisions/ARC-52.md`, note of 2026-12-29;
//! `clients/3d-spike/PRESENTATION.md` §6).
//!
//! Neither is drawn unless the file asks for it, so a place whose tags a pack does not know keeps its sky. Each style is
//! checked as it is used, the default with the tag's changes: a ceiling lies on walls, and a ceiling's lamps hang under it.

use serde::Deserialize;

use super::{Refusal, Shells, ShellsCode, Style, styles};
use crate::depiction_schema::Colour;

/// The drawn height of a wall whose style gives none, metres.
pub const WALL_M: f64 = 3.0;
/// The lowest ceiling, metres.
const LOWEST_M: f64 = 2.3;
/// How far under the ceiling a lamp hangs at least, metres.
const UNDER_M: f64 = 0.1;

/// A slab over a room, on its walls.
#[derive(Debug, Clone, Default, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Ceiling {
    /// A material slug of `materials`; absent: the client's plain grey.
    #[serde(default)]
    pub material: Option<String>,
    /// Its height over the floor, 2.3 to 20 m; absent: the walls'. The walls go up to it.
    #[serde(default)]
    pub height_m: Option<f64>,
    /// The slab's thickness, 0.02 to 1 m; absent: 0.1.
    #[serde(default)]
    pub thick_m: Option<f64>,
    /// Its form; absent: `flat`.
    #[serde(default)]
    pub form: Option<Form>,
}

/// The forms of a ceiling that are drawn.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Form {
    /// Level all over.
    Flat,
}

/// The lamps of a room. They burn day and night, and say nothing about the world.
#[derive(Debug, Clone, Default, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Lamps {
    /// How they are fixed; absent: `ceiling`.
    #[serde(default)]
    pub kind: Option<LampKind>,
    /// The wanted distance between two, 1 to 20 m. Must be given.
    #[serde(default)]
    pub spacing_m: Option<f64>,
    /// Their height over the floor, above 0 and at least 0.1 m under the ceiling; absent: 0.3 m under it.
    #[serde(default)]
    pub up_m: Option<f64>,
    /// `#rrggbb`. Must be given.
    #[serde(default)]
    pub colour: Option<Colour>,
    /// Godot's light energy, a multiplier, above 0 and at most 16. Must be given.
    #[serde(default)]
    pub energy: Option<f64>,
    /// How far the light goes, above 0 and at most 30 m. Must be given.
    #[serde(default)]
    pub range_m: Option<f64>,
    /// The most lamps in one room, 1 to 32; absent: 8.
    #[serde(default)]
    pub at_most: Option<u32>,
    /// The distance kept from every solid, 0 to 5 m; absent: 0.3.
    #[serde(default)]
    pub clear_m: Option<f64>,
    /// How long a lamp takes to come and go, 0 to 10 s; absent: 0.5.
    #[serde(default)]
    pub fade_s: Option<f64>,
    /// How long it stays on out of sight, 0 to 60 s; absent: 1.
    #[serde(default)]
    pub linger_s: Option<f64>,
    /// Whether it throws shadows; absent: yes.
    #[serde(default)]
    pub shadow: Option<bool>,
}

/// The kinds of lamp that are drawn.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum LampKind {
    /// Under the ceiling, spread over the room.
    Ceiling,
}

/// Every number of `style`, named `name`, is within its range.
pub(super) fn check_ranges(name: &str, style: &Style) -> Result<(), Refusal> {
    let between = |field: &str, value: Option<f64>, low: f64, high: f64| match value {
        Some(value) if !(low..=high).contains(&value) => Err((
            ShellsCode::OutOfRange,
            format!("{name}.{field}: {value} is outside [{low}, {high}]"),
        )),
        _ => Ok(()),
    };
    let positive = |field: &str, value: Option<f64>, high: f64| {
        value.map_or(Ok(()), |value| {
            super::within(&format!("{name}.{field}"), value, 0.0, high)
        })
    };
    if let Some(Some(ceiling)) = &style.ceiling {
        between("ceiling.height_m", ceiling.height_m, LOWEST_M, 20.0)?;
        between("ceiling.thick_m", ceiling.thick_m, 0.02, 1.0)?;
    }
    if let Some(Some(lamps)) = &style.lamps {
        between("lamps.spacing_m", lamps.spacing_m, 1.0, 20.0)?;
        positive("lamps.up_m", lamps.up_m, 20.0)?;
        positive("lamps.energy", lamps.energy, 16.0)?;
        positive("lamps.range_m", lamps.range_m, 30.0)?;
        between("lamps.at_most", lamps.at_most.map(f64::from), 1.0, 32.0)?;
        between("lamps.clear_m", lamps.clear_m, 0.0, 5.0)?;
        between("lamps.fade_s", lamps.fade_s, 0.0, 10.0)?;
        between("lamps.linger_s", lamps.linger_s, 0.0, 60.0)?;
    }
    Ok(())
}

/// Every style can be drawn as it is used: the default alone, and changed by each tag.
pub(super) fn check_used(shells: &Shells) -> Result<(), Refusal> {
    for (name, style) in styles(shells) {
        let over = (name != "default").then_some(style);
        Used::of(&shells.default, over)
            .check()
            .map_err(|why| (ShellsCode::Undrawable, format!("{name}.{why}")))?;
    }
    Ok(())
}

/// What the checks read of one style as it is used.
struct Used {
    /// The walls' height; `None` without walls.
    walls_m: Option<f64>,
    ceiling: Option<Ceiling>,
    lamps: Option<Lamps>,
}

impl Used {
    fn of(default: &Style, over: Option<&Style>) -> Self {
        let mut used = Self {
            walls_m: Some(WALL_M),
            ceiling: None,
            lamps: None,
        };
        for style in core::iter::once(default).chain(over) {
            if let Some(wall) = &style.wall {
                used.walls_m = wall
                    .as_ref()
                    .map(|wall| wall.height_m.or(used.walls_m).unwrap_or(WALL_M));
            }
            if let Some(ceiling) = &style.ceiling {
                used.ceiling = ceiling
                    .as_ref()
                    .map(|it| changed_ceiling(used.ceiling.take(), it));
            }
            if let Some(lamps) = &style.lamps {
                used.lamps = lamps
                    .as_ref()
                    .map(|it| changed_lamps(used.lamps.take(), it));
            }
        }
        used
    }

    fn check(&self) -> Result<(), String> {
        let under = match (&self.ceiling, self.walls_m) {
            (None, _) => None,
            (Some(_), None) => {
                return Err(
                    "ceiling: nothing carries it, since the style has no walls; write \
                     `\"ceiling\": null` here"
                        .to_owned(),
                );
            }
            (Some(ceiling), Some(walls_m)) => {
                let height = ceiling.height_m.unwrap_or(walls_m);
                if height < LOWEST_M {
                    return Err(format!(
                        "ceiling: {height} m, the walls' `height_m`, is lower than {LOWEST_M} m"
                    ));
                }
                Some(height)
            }
        };
        let Some(lamps) = &self.lamps else {
            return Ok(());
        };
        let Some(height) = under else {
            return Err(
                "lamps: they hang from a ceiling and the style has none; write `\"lamps\": null` here"
                    .to_owned(),
            );
        };
        for (field, given) in [
            ("spacing_m", lamps.spacing_m.is_some()),
            ("colour", lamps.colour.is_some()),
            ("energy", lamps.energy.is_some()),
            ("range_m", lamps.range_m.is_some()),
        ] {
            if !given {
                return Err(format!("lamps.{field}: must be given"));
            }
        }
        match lamps.up_m {
            Some(up) if up > height - UNDER_M => Err(format!(
                "lamps.up_m: {up} is less than {UNDER_M} m under the ceiling at {height} m"
            )),
            _ => Ok(()),
        }
    }
}

fn changed_ceiling(base: Option<Ceiling>, over: &Ceiling) -> Ceiling {
    let base = base.unwrap_or_default();
    let over = over.clone();
    Ceiling {
        material: over.material.or(base.material),
        height_m: over.height_m.or(base.height_m),
        thick_m: over.thick_m.or(base.thick_m),
        form: over.form.or(base.form),
    }
}

fn changed_lamps(base: Option<Lamps>, over: &Lamps) -> Lamps {
    let base = base.unwrap_or_default();
    let over = over.clone();
    Lamps {
        kind: over.kind.or(base.kind),
        spacing_m: over.spacing_m.or(base.spacing_m),
        up_m: over.up_m.or(base.up_m),
        colour: over.colour.or(base.colour),
        energy: over.energy.or(base.energy),
        range_m: over.range_m.or(base.range_m),
        at_most: over.at_most.or(base.at_most),
        clear_m: over.clear_m.or(base.clear_m),
        fade_s: over.fade_s.or(base.fade_s),
        linger_s: over.linger_s.or(base.linger_s),
        shadow: over.shadow.or(base.shadow),
    }
}
