//! `mineworld far-field` — a world chooses its far field from a reviewed set of settings (`DECISIONS.md`
//! `ARC-376`, `MODULE_SPEC.md` §6.1.1 "Settings").
//!
//! ```text
//! mineworld far-field <WORLD> --setting <SETTING> --into <DIR> [--force]
//!     <DIR>/2D and <DIR>/3D: each a minimal valid Presentation Pack holding far_field/<id>.yaml
//! mineworld far-field --list
//!     each setting's first SETTING.md line
//! ```
//!
//! A setting is a real place's reviewed far field, held once in `presentation/settings/<setting>/` with
//! the placeholder scope `{world}`; it is embedded here, so the clone and the bundle offer the same set. The
//! command writes the world's own copy, scoped to its id, every citation noting the choice, and validates
//! what it wrote with `mineworld packs validate`'s code before it says so. Nothing else chooses a setting:
//! no client, no server, no world file (`ARC-102` keeps its refusal; the clients read the copy only when
//! given `--far-field=<pack-dir>`).
//!
//! The command does not judge whether the world's places fit inside the setting's reach: where places lie
//! relative to one another is the clients' layout (`ARC-45`, `ARC-52`), and a copy of that rule here would
//! drift from theirs. It prints the reach and says it is unchecked; the review stills judge a world.

use std::path::{Path, PathBuf};

use mineworld_packages::far_field::FAR_FIELD_DIR;
use mineworld_worldpack::{PackRoots, SettlementKind, WorldPack};
use serde_json::Value;

use crate::described;
use crate::packs::presentation_pack;

/// The exit status of every refusal of this command (ON-c1 §4.2), as clap's for a malformed command line.
pub const REFUSED: u8 = 2;

/// The scope a setting's files hold until a world is chosen.
const PLACEHOLDER: &str = "{world}";

/// The keys whose strings are citations (`MODULE_SPEC.md` §6.1.1).
const CITATIONS: [&str; 3] = ["source", "datum_source", "visibility_source"];

/// One reviewed setting, embedded from `presentation/settings/<name>/`.
pub struct Setting {
    /// Its name, as `--setting` takes it.
    pub name: &'static str,
    /// Its 2D far field, scope `{world}`.
    pub two_d: &'static str,
    /// Its 3D far field, scope `{world}`.
    pub three_d: &'static str,
    /// Its `SETTING.md`; the first line is what `--list` prints.
    pub note: &'static str,
}

/// The reviewed set, in the order `--list` prints it.
pub const SETTINGS: [Setting; 2] = [
    Setting {
        name: "coast",
        two_d: include_str!("../../../presentation/settings/coast/2d.yaml"),
        three_d: include_str!("../../../presentation/settings/coast/3d.yaml"),
        note: include_str!("../../../presentation/settings/coast/SETTING.md"),
    },
    Setting {
        name: "lake-hills",
        two_d: include_str!("../../../presentation/settings/lake-hills/2d.yaml"),
        three_d: include_str!("../../../presentation/settings/lake-hills/3d.yaml"),
        note: include_str!("../../../presentation/settings/lake-hills/SETTING.md"),
    },
];

/// What `mineworld far-field` was asked to do.
pub struct Request<'a> {
    /// The World Pack's directory.
    pub world: &'a Path,
    /// The setting's name.
    pub setting: &'a str,
    /// Where the two packs go.
    pub into: &'a Path,
    /// Whether an existing file may be replaced.
    pub force: bool,
}

/// One pack to write: its folder under `--into`, its dimension word, and its far field.
struct Target {
    folder: &'static str,
    dimension: &'static str,
    template: &'static str,
}

/// `--list`: each setting's summary line.
pub fn list() -> Result<(), String> {
    for setting in &SETTINGS {
        println!("{}", summary(setting));
    }
    Ok(())
}

fn summary(setting: &Setting) -> &'static str {
    setting.note.lines().next().unwrap_or(setting.name)
}

/// Writes the world's far-field packs from the chosen setting, validates them, and says where they are.
pub fn choose(request: &Request<'_>, roots: &PackRoots) -> Result<(), String> {
    let setting = SETTINGS
        .iter()
        .find(|setting| setting.name == request.setting)
        .ok_or_else(|| {
            let known: Vec<&str> = SETTINGS.iter().map(|setting| setting.name).collect();
            format!(
                "[mineworld] far-field: no setting '{}'; the settings are: {}",
                request.setting,
                known.join(", ")
            )
        })?;
    // The world as the loader reads it: its id (which is its directory's name, or the loader refuses it,
    // naming both) and whether it is a town.
    let world = WorldPack::read_with(request.world, roots).map_err(described)?;
    let id = world.id().to_owned();
    if let Some(settlement) = world.settlement()
        && matches!(settlement.kind(), SettlementKind::Town { .. })
    {
        return Err(format!(
            "[mineworld] far-field: {id} declares far-field slots; a setting cannot fill them — write \
             its far field by hand (MODULE_SPEC §6.1.1)"
        ));
    }
    let targets = [
        Target {
            folder: "2D",
            dimension: "2d",
            template: setting.two_d,
        },
        Target {
            folder: "3D",
            dimension: "3d",
            template: setting.three_d,
        },
    ];
    let mut files: Vec<(PathBuf, String)> = Vec::new();
    for target in &targets {
        let dir = request.into.join(target.folder);
        files.extend(pack_files(&dir, &id, setting, target)?);
    }
    if !request.force
        && let Some((existing, _)) = files.iter().find(|(path, _)| path.exists())
    {
        return Err(format!(
            "[mineworld] far-field: {} already exists; pass --force to replace it",
            existing.display()
        ));
    }
    for (path, text) in &files {
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent).map_err(|error| {
                format!("[mineworld] cannot create {}: {error}", parent.display())
            })?;
        }
        std::fs::write(path, text)
            .map_err(|error| format!("[mineworld] cannot write {}: {error}", path.display()))?;
    }
    let mut written = Vec::new();
    for target in &targets {
        let dir = request.into.join(target.folder);
        presentation_pack(&dir)?;
        written.push(absolute(&dir));
    }
    let place = place(setting);
    println!(
        "wrote {} and {}: the {} setting ({place}) around world key {id}; open the clients with \
         --world-key={id} --far-field={} (2D) or {} (3D)",
        written[0], written[1], setting.name, written[0], written[1],
    );
    println!(
        "  reach      {} (not checked against the world: judge its extremes in the clients)",
        reach(setting)
    );
    for warning in reach_warnings(&world, setting) {
        println!("  warning    {warning}");
    }
    Ok(())
}

/// The places whose own known points already span more than the setting's reach (the smaller of 2D and
/// 3D): a warning each, never a refusal (Q-OC-9 as ruled 2026-11-30). A place's points are the doorways
/// stated in its frame (its own passages' `here`, others' `there`) and the people who start in it; half the
/// largest distance between two of them is a lower bound on the place's half-diagonal, wherever the clients
/// lay it out, so a warning is never false. A place with fewer than two known points says nothing.
fn reach_warnings(world: &WorldPack, setting: &Setting) -> Vec<String> {
    let of = |template: &str| -> Option<f64> {
        serde_json::from_str::<Value>(template)
            .ok()?
            .pointer("/boundary/reach_m")?
            .as_f64()
    };
    let Some(reach) = of(setting.two_d)
        .into_iter()
        .chain(of(setting.three_d))
        .reduce(f64::min)
    else {
        return Vec::new();
    };
    let metres = |p: &mineworld_worldpack::format::AuthoredPosition| {
        (
            f64::from(p.x.value()) / 1000.0,
            f64::from(p.y.value()) / 1000.0,
        )
    };
    let mut points: std::collections::BTreeMap<&str, Vec<(f64, f64)>> = Default::default();
    for (key, place) in world.places() {
        for passage in &place.passages {
            if let Some(here) = &passage.here {
                points.entry(key.as_str()).or_default().push(metres(here));
            }
            if let Some(there) = &passage.there {
                points
                    .entry(passage.to.as_str())
                    .or_default()
                    .push(metres(there));
            }
        }
    }
    for person in world.people().values() {
        if let Some(location) = &person.location
            && let Some(position) = &location.position
        {
            points
                .entry(location.place.as_str())
                .or_default()
                .push(metres(position));
        }
    }
    let mut warnings = Vec::new();
    for (place, known) in points {
        let span = known
            .iter()
            .flat_map(|a| known.iter().map(move |b| (a.0 - b.0).hypot(a.1 - b.1)))
            .fold(0.0, f64::max);
        if span / 2.0 > reach {
            warnings.push(format!(
                "the place {place} spans at least {span:.0} m between its own doorways and starting people, \
                 so it reaches past the {} setting's reach of {reach:.0} m from any origin: its far field may \
                 show a gap or a wall (MODULE_SPEC §6.1.1, Settings)",
                setting.name
            ));
        }
    }
    warnings
}

/// The four files of one dimension's pack.
fn pack_files(
    dir: &Path,
    id: &str,
    setting: &Setting,
    target: &Target,
) -> Result<Vec<(PathBuf, String)>, String> {
    let pack_id = format!("{id}-far-field-{}", target.dimension);
    let pack_file = format!(
        "# The far field of the world {id}, the setting {setting} chosen for it by `mineworld far-field`\n\
         # (docs/decisions/ARC-376.md). SETTING.md beside this file says which place it is.\n\
         id: {pack_id}\n\
         type: presentation-pack\n\
         version: 0.1.0\n\
         mineworld: \"^0.1\"\n\
         license: MIT\n\
         authors: [MineWorld contributors]\n",
        setting = setting.name,
    );
    let manifest = format!("id: {pack_id}\ndimension: [{}]\n", target.dimension);
    Ok(vec![
        (dir.join("pack.yaml"), pack_file),
        (dir.join("manifest.yaml"), manifest),
        (
            dir.join(FAR_FIELD_DIR).join(format!("{id}.yaml")),
            instantiate(target.template, id, setting.name)?,
        ),
        (dir.join("SETTING.md"), setting.note.to_owned()),
    ])
}

/// A setting's far field for the world `id`: its scope the world, every citation ending
/// `; setting <setting>, chosen for <id>`.
fn instantiate(template: &str, id: &str, setting: &str) -> Result<String, String> {
    let mut field: Value = serde_json::from_str(template).map_err(|error| {
        format!("[mineworld] far-field: the setting {setting} is not readable: {error}")
    })?;
    match field.pointer_mut("/scope/world") {
        Some(scope) if scope.as_str() == Some(PLACEHOLDER) => *scope = Value::from(id),
        _ => {
            return Err(format!(
                "[mineworld] far-field: the setting {setting} has no placeholder scope {PLACEHOLDER}"
            ));
        }
    }
    cite(&mut field, &format!(", chosen for {id}"));
    let mut text = serde_json::to_string_pretty(&field)
        .map_err(|error| format!("[mineworld] far-field: {error}"))?;
    text.push('\n');
    Ok(text)
}

/// Appends `note` to every citation string under `node`.
fn cite(node: &mut Value, note: &str) {
    match node {
        Value::Object(map) => {
            for (key, value) in map.iter_mut() {
                match value {
                    Value::String(text) if CITATIONS.contains(&key.as_str()) => text.push_str(note),
                    other => cite(other, note),
                }
            }
        }
        Value::Array(items) => items.iter_mut().for_each(|item| cite(item, note)),
        _ => {}
    }
}

/// The place a setting shows, from its summary line (`<name>: <place> (reach …); suits …`).
fn place(setting: &Setting) -> &'static str {
    let line = summary(setting);
    let after = line
        .split_once(": ")
        .map_or(line, |(_, rest)| rest)
        .split(" (reach")
        .next()
        .unwrap_or(line);
    after.split(',').next().unwrap_or(after)
}

/// The setting's reach in each dimension, from its far fields.
fn reach(setting: &Setting) -> String {
    let of = |template: &str| -> String {
        serde_json::from_str::<Value>(template)
            .ok()
            .and_then(|field| field.pointer("/boundary/reach_m").cloned())
            .map_or_else(|| "?".to_owned(), |reach| format!("{reach} m"))
    };
    format!(
        "2D {}, 3D {} from the origin; the source world's extent is in SETTING.md",
        of(setting.two_d),
        of(setting.three_d)
    )
}

/// `path` made absolute against the working directory, for the line a person copies, written with `/` on
/// every OS (as `packs` writes a directory): on Windows both are separators, so nothing is lost.
fn absolute(path: &Path) -> String {
    let path = std::path::absolute(path).unwrap_or_else(|_| path.to_path_buf());
    if cfg!(windows) {
        path.display().to_string().replace('\\', "/")
    } else {
        path.display().to_string()
    }
}
