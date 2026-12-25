//! T-3 (`pr-mt1-traits-social.md` D-MT1-2, C5, N3; M-10): profile lists. `profile: [san-diego-county,
//! us-adults-mbti]` samples 1 000 synthetic adults with the one population seed; every MBTI axis's share of
//! positive scores is within 0.5 pp of its cited share (stratified quantiles, `numeric_group`), T–F within
//! one person of its target in each sex; the pooled profile serves a world without sex; adding the second
//! profile changes no value the first resolves; overlap and order are refused by name.

use std::collections::BTreeMap;
use std::path::PathBuf;

use mineworld_attributes_model::config::{AttributesConfiguration, ProfileChoice};
use mineworld_attributes_model::declaration::{AttributesFile, VocabulariesFile};
use mineworld_attributes_model::profile::{Profile, ProfileFile, build};
use mineworld_attributes_model::sample::{Member, Resolution, Words, resolve};
use mineworld_attributes_model::{AttributeValue, Catalogue, DataFile, QualifiedId};
use mineworld_authoring::{DataDirectory, DataOrigin, DataSource};
use mineworld_contracts::Tags;

const ENTITIES: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../../entities");

const SEED: &str = "mt1-profile-list";

fn read(path: &str) -> String {
    std::fs::read_to_string(format!("{ENTITIES}/{path}")).expect("readable")
}

fn origin(pack: &str, directory: &'static str, path: &str) -> DataOrigin {
    DataOrigin {
        pack: pack.to_owned(),
        source: DataSource::EntityPack,
        directory: DataDirectory::from_static(directory),
        path: PathBuf::from(path),
    }
}

/// The `core` catalogue (person-attributes' attributes and vocabularies) and traits-mbti's axes.
fn catalogue() -> Catalogue {
    let mut files = Vec::new();
    for directory in ["attributes", "vocabularies"] as [&'static str; 2] {
        let mut names: Vec<_> =
            std::fs::read_dir(format!("{ENTITIES}/person-attributes/{directory}"))
                .expect("listed")
                .map(|entry| {
                    entry
                        .expect("an entry")
                        .file_name()
                        .into_string()
                        .expect("utf-8")
                })
                .filter(|name| name.ends_with(".yaml"))
                .collect();
        names.sort();
        for name in names {
            let path = format!("{directory}/{name}");
            let text = read(&format!("person-attributes/{path}"));
            let file = if directory == "attributes" {
                DataFile::Attributes(
                    serde_saphyr::from_str::<AttributesFile>(&text).expect("decodes"),
                )
            } else {
                DataFile::Vocabularies(
                    serde_saphyr::from_str::<VocabulariesFile>(&text).expect("decodes"),
                )
            };
            files.push((origin("person-attributes", directory, &path), file));
        }
    }
    let mbti: AttributesFile =
        serde_saphyr::from_str(&read("traits-mbti/attributes/mbti.yaml")).expect("decodes");
    files.push((
        origin("traits-mbti", "attributes", "attributes/mbti.yaml"),
        DataFile::Attributes(mbti),
    ));
    Catalogue::build(&files).expect("builds")
}

/// Every profile file the test world could name, `edit` applied to us-adults-mbti's text.
fn files(edit: impl Fn(String) -> String) -> Vec<(PathBuf, ProfileFile)> {
    [
        ("populations-us/populations/san-diego-county.yaml", false),
        ("traits-mbti/populations/us-adults-mbti.yaml", true),
        ("traits-mbti/populations/us-adults-mbti-pooled.yaml", false),
    ]
    .into_iter()
    .map(|(path, edited)| {
        let text = read(path);
        let text = if edited { edit(text) } else { text };
        (
            PathBuf::from(path),
            serde_saphyr::from_str::<ProfileFile>(&text).expect("decodes"),
        )
    })
    .collect()
}

fn configuration(choice: ProfileChoice) -> AttributesConfiguration {
    AttributesConfiguration {
        format: 1,
        profile: Some(choice),
        seed: Some(SEED.to_owned()),
        salt: 0,
        lock: None,
        backend: None,
        mask: None,
        newcomers: None,
    }
}

fn list(ids: &[&str]) -> ProfileChoice {
    ProfileChoice::List(ids.iter().map(|id| (*id).to_owned()).collect())
}

fn built(catalogue: &Catalogue, choice: ProfileChoice) -> Result<Profile, String> {
    build(catalogue, &files(|text| text), Some(&configuration(choice)))
        .map(|profile| profile.expect("named"))
        .map_err(|error| error.to_string())
}

fn population(catalogue: &Catalogue, profile: &Profile, n: usize) -> Resolution {
    let keys: Vec<String> = (1..=n).map(|index| format!("adult-{index:05}")).collect();
    let tags = Tags::default();
    let members: Vec<Member<'_>> = keys
        .iter()
        .map(|key| Member {
            key,
            tags: &tags,
            authored: None,
        })
        .collect();
    resolve(
        catalogue,
        Some(profile),
        None,
        Words::new(SEED, 0),
        &members,
    )
    .expect("resolves")
}

fn id(text: &str) -> QualifiedId {
    QualifiedId::new(text).expect("an id")
}

/// `(positive, total)` of `axis`, overall and per value of `given`.
fn positives(
    resolution: &Resolution,
    axis: &str,
    given: Option<&str>,
) -> ((u64, u64), BTreeMap<String, (u64, u64)>) {
    let mut overall = (0, 0);
    let mut by = BTreeMap::new();
    for values in resolution.people.values() {
        let Some((AttributeValue::Quantity(score), _)) = values.get(&id(axis)) else {
            continue;
        };
        let positive = u64::from(score.value() > 0);
        overall.0 += positive;
        overall.1 += 1;
        if let Some(given) = given
            && let Some((AttributeValue::Category(parent), _)) = values.get(&id(given))
        {
            let entry = by.entry(parent.to_string()).or_insert((0, 0));
            entry.0 += positive;
            entry.1 += 1;
        }
    }
    (overall, by)
}

/// Within 0.5 pp of `share` (per mille) of `total`.
fn within_half_point((positive, total): (u64, u64), share: u64) -> bool {
    (positive * 1_000).abs_diff(share * total) <= 5 * total
}

#[test]
fn a_thousand_adults_from_the_list_match_every_axis() {
    let catalogue = catalogue();
    let profile = built(&catalogue, list(&["san-diego-county", "us-adults-mbti"])).expect("builds");
    let people = population(&catalogue, &profile, 1_000);
    for (axis, share) in [
        ("traits-mbti.ei", 493),
        ("traits-mbti.sn", 267),
        ("traits-mbti.jp", 459),
    ] {
        let (overall, _) = positives(&people, axis, None);
        assert_eq!(overall.1, 1_000, "{axis} drawn for everyone");
        assert!(within_half_point(overall, share), "{axis}: {overall:?}");
    }
    let (overall, by_sex) = positives(&people, "traits-mbti.tf", Some("core.natal-sex"));
    assert_eq!(overall.1, 1_000);
    for (sex, share) in [("female", 755), ("male", 435)] {
        let (positive, total) = by_sex[sex];
        let target = share * total;
        assert!(
            (positive * 1_000).abs_diff(target) <= 1_000,
            "{sex}: {positive} of {total}, target {}",
            target / 1_000
        );
    }
}

#[test]
fn the_pooled_profile_serves_a_world_without_sex() {
    let catalogue = catalogue();
    let profile = built(
        &catalogue,
        ProfileChoice::One("us-adults-mbti-pooled".to_owned()),
    )
    .expect("builds");
    let people = population(&catalogue, &profile, 1_000);
    let (overall, _) = positives(&people, "traits-mbti.tf", None);
    assert_eq!(overall.1, 1_000);
    assert!(within_half_point(overall, 598), "{overall:?}");
    // The sex-given profile alone draws no T–F: the sampler skips a member without the parent (N3).
    let alone = built(&catalogue, ProfileChoice::One("us-adults-mbti".to_owned())).expect("builds");
    let (skipped, _) = positives(&population(&catalogue, &alone, 100), "traits-mbti.tf", None);
    assert_eq!(skipped.1, 0);
}

/// C5: independent draws are reported against the 3σ bound, never asserted tighter.
#[test]
fn independent_draws_are_reported_against_three_sigma() {
    let catalogue = catalogue();
    let independent =
        files(|text| text.replace("clip_sd: 3\n", "clip_sd: 3\n    stratify: false\n"));
    let profile = build(
        &catalogue,
        &independent,
        Some(&configuration(list(&[
            "san-diego-county",
            "us-adults-mbti",
        ]))),
    )
    .expect("builds")
    .expect("named");
    let people = population(&catalogue, &profile, 1_000);
    let ((positive, total), _) = positives(&people, "traits-mbti.ei", None);
    let error_per_mille = (positive * 1_000).abs_diff(493 * total) / total;
    println!(
        "stratify: false, ei: {positive} of {total} positive, error {error_per_mille} ‰ (3σ ≈ 47 ‰)"
    );
    assert!(error_per_mille <= 47, "{error_per_mille} ‰");
}

/// M-10: listing a second profile changes no value the first resolves.
#[test]
fn adding_the_second_profile_changes_no_value_of_the_first() {
    let catalogue = catalogue();
    let first = built(
        &catalogue,
        ProfileChoice::One("san-diego-county".to_owned()),
    )
    .expect("builds");
    let both = built(&catalogue, list(&["san-diego-county", "us-adults-mbti"])).expect("builds");
    let alone = population(&catalogue, &first, 300);
    let listed = population(&catalogue, &both, 300);
    for (person, values) in &alone.people {
        let other = &listed.people[person];
        for (attribute, (value, _)) in values {
            assert_eq!(
                Some(value),
                other.get(attribute).map(|(v, _)| v),
                "{person} {attribute}"
            );
        }
        assert!(other.contains_key(&id("traits-mbti.ei")));
    }
}

#[test]
fn overlap_and_order_are_refused_by_name() {
    let catalogue = catalogue();
    let overlap = built(
        &catalogue,
        list(&["us-adults-mbti", "us-adults-mbti-pooled"]),
    )
    .expect_err("two profiles cover the axes");
    assert!(overlap.contains("ProfileOverlap"), "{overlap}");
    let order = built(&catalogue, list(&["us-adults-mbti", "san-diego-county"]))
        .expect_err("T–F is given sex, which a later profile covers");
    assert!(order.contains("ProfileOrder"), "{order}");
}
