//! S34-B drawing-coordinate oracle: measured visual seats, never furnishing origins.
//! Targets/triangles were measured and independently reviewed before authoring the displacements.
use serde_json::Value;
use std::path::Path;

const ROOT: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../..");
const EVIDENCE: &str = include_str!("fixtures/seat-surfaces.json");
fn read(path: &str) -> Value {
    serde_saphyr::from_str(&std::fs::read_to_string(Path::new(ROOT).join(path)).unwrap()).unwrap()
}
fn number(v: &Value) -> f64 {
    v.as_f64().expect("finite coordinate")
}
fn near(actual: f64, expected: f64, label: &str) {
    assert!(
        (actual - expected).abs() <= 0.010,
        "{label}: {actual} != {expected} (10 mm)"
    );
}
// Vertical ray against the selected original triangle, including curved surfaces and gaps.
fn height(triangle: &Value, x: f64, z: f64) -> Option<f64> {
    let a = &triangle[0];
    let b = &triangle[1];
    let c = &triangle[2];
    let bx = number(&b[0]) - number(&a[0]);
    let bz = number(&b[2]) - number(&a[2]);
    let cx = number(&c[0]) - number(&a[0]);
    let cz = number(&c[2]) - number(&a[2]);
    let det = bx * cz - bz * cx;
    if det.abs() < 1e-12 {
        return None;
    }
    let dx = x - number(&a[0]);
    let dz = z - number(&a[2]);
    let u = (dx * cz - dz * cx) / det;
    let v = (bx * dz - bz * dx) / det;
    (u >= -1e-8 && v >= -1e-8 && u + v <= 1.0 + 1e-8).then(|| {
        number(&a[1]) + u * (number(&b[1]) - number(&a[1])) + v * (number(&c[1]) - number(&a[1]))
    })
}

#[test]
fn all_cafe_depictions_match_independently_measured_drawing_anchors() {
    let evidence: Value = serde_json::from_str(EVIDENCE).unwrap();
    let bindings = read("presentation/mineworld-default/3D/furniture/furnishings.yaml");
    for world in ["social-cafe", "market-town"] {
        let source = read(&format!("worlds/{world}/places/cafe.yaml"));
        let depiction = read(&format!(
            "presentation/mineworld-default/3D/sit_points/{world}.yaml"
        ));
        assert_eq!(depiction["format"], 2);
        assert_eq!(depiction["scope"]["world"], world);
        let points = depiction["points"].as_array().unwrap();
        // the café's nine measured anchors; the street benches' rows are S34-f's, written by
        // tools/presentation/sit_point_depictions.py from the drawn art and judged by the 3D `--sit-points` gate
        let cafe = points
            .iter()
            .filter(|p| p["tags"].as_array().unwrap().contains(&Value::from("cafe")))
            .count();
        assert_eq!(cafe, 9);
        for target in evidence["targets"]
            .as_array()
            .unwrap()
            .iter()
            .filter(|t| t["world"] == world)
        {
            let matches: Vec<_> = points
                .iter()
                .filter(|p| p["point"] == target["point"])
                .collect();
            assert_eq!(matches.len(), 1);
            let dep = matches[0];
            assert_eq!(dep["prop"], target["prop"]);
            assert!(dep.get("seat_offset_m").is_none());
            let tags = dep["tags"].as_array().unwrap();
            assert!(!tags.is_empty());
            assert!(
                tags.iter()
                    .all(|t| source["tags"].as_array().unwrap().contains(t))
            );
            let point = source["sit-points"]
                .as_array()
                .unwrap()
                .iter()
                .find(|p| p["key"] == target["point"])
                .unwrap();
            let x =
                number(&point["at"]["x"]) / 1000.0 + number(&dep["seat_displacement_m"]["east"]);
            let north =
                number(&point["at"]["y"]) / 1000.0 + number(&dep["seat_displacement_m"]["north"]);
            near(
                x,
                number(&target["drawing_anchor_place_m"][0]),
                "east drawing anchor",
            );
            near(
                north,
                number(&target["drawing_anchor_place_m"][1]),
                "north drawing anchor",
            );
            near(
                number(&dep["seat_height_m"]),
                number(&target["seat_height_m"]),
                "seat height",
            );
            let prop = source["body"]["furnishings"]
                .as_array()
                .unwrap()
                .iter()
                .find(|p| p["key"] == target["prop"])
                .unwrap();
            let binding = &bindings["kinds"][prop["kind"].as_str().unwrap()];
            assert_eq!(binding["model"], target["model"]);
            let yaw =
                ((number(&binding["front_md"]) - number(&prop["facing"])) / 1000.0).to_radians();
            let dx = x - number(&prop["at"]["x"]) / 1000.0;
            let dz = -(north - number(&prop["at"]["y"]) / 1000.0);
            let local_x = yaw.cos() * dx - yaw.sin() * dz;
            let local_z = yaw.sin() * dx + yaw.cos() * dz;
            let surface = &evidence["surfaces"][target["model"].as_str().unwrap()];
            let measured = surface["triangles_m"]
                .as_array()
                .unwrap()
                .iter()
                .filter_map(|t| height(t, local_x, local_z))
                .reduce(f64::max)
                .expect("drawing anchor intersects selected visual seat triangles");
            near(
                number(&dep["seat_height_m"]),
                measured,
                "independent selected surface height",
            );
        }
    }
}

/// The sit point `key` of the one Lakeside place whose tags hold every one of `tags` and none of `unless`.
fn world_point(tags: &Value, unless: &Value, key: &str) -> Value {
    let has =
        |place: &Value, tag: &Value| place["tags"].as_array().is_some_and(|t| t.contains(tag));
    let mut found = Vec::new();
    for entry in std::fs::read_dir(Path::new(ROOT).join("worlds/lakeside/places")).unwrap() {
        let path = entry.unwrap().path();
        let place: Value =
            serde_saphyr::from_str(&std::fs::read_to_string(&path).unwrap()).unwrap();
        let wanted = tags.as_array().unwrap().iter().all(|t| has(&place, t));
        let barred = unless
            .as_array()
            .is_some_and(|u| u.iter().any(|t| has(&place, t)));
        if wanted && !barred {
            found.extend(
                place["sit-points"]
                    .as_array()
                    .into_iter()
                    .flatten()
                    .filter(|p| p["key"] == key)
                    .cloned(),
            );
        }
    }
    assert_eq!(found.len(), 1, "one world sit point {key}");
    found.remove(0)
}

/// S34-e's legacy corpus, regenerated by S34-c2 with S34-e's generators on the world's own points
/// (`pr-s34c-world-sit-points.md` §11.2 BC-c2-8).
#[test]
fn lakeside_calibrated_scalar_rows_retain_the_frozen_coordinates() {
    let evidence: Value = serde_json::from_str(EVIDENCE).unwrap();
    let depiction = read("presentation/mineworld-default/3D/sit_points/lakeside.yaml");
    assert_eq!(depiction["format"], 1);
    let points = depiction["points"].as_array().unwrap();
    assert_eq!(points.len(), 29);
    for row in evidence["legacy"]["rows"].as_array().unwrap() {
        let dep = points
            .iter()
            .find(|p| p["point"] == row["point"] && p["tags"] == row["tags"])
            .unwrap();
        assert!(dep.get("seat_displacement_m").is_none());
        // S34-c2 (ARC-172): the depiction carries no position; each row's point is the world's own
        // sit point, read here from the place file, never from the corpus.
        assert!(dep.get("fallback").is_none(), "no fallback position");
        let expected = &row["world_expected"];
        let world = world_point(&dep["tags"], &dep["unless"], row["point"].as_str().unwrap());
        assert_eq!(
            row["world"][0]["at"], world["at"],
            "the corpus row is the world's point"
        );
        let at = &world["at"];
        assert_eq!(dep["prop"], expected["prop"]);
        assert_eq!(dep["seat_height_m"], expected["seat_height_m"]);
        let yaw = (number(&world["facing"]) / 1000.0).to_radians();
        let offset = number(&dep["seat_offset_m"]) * 1000.0;
        for (actual, want) in [
            (
                number(&at["x"]) - yaw.sin() * offset,
                number(&expected["pelvis"][0]),
            ),
            (
                number(&at["y"]) - yaw.cos() * offset,
                number(&expected["pelvis"][1]),
            ),
        ] {
            // Independent f64 calculation versus frozen engine Vector2. Exact engine parity is in sit_pose_check.
            assert!(
                (actual - want).abs() < 0.002,
                "legacy calibration changed: {actual} != {want}"
            );
        }
    }
    let surfaces = evidence["legacy_surfaces"].as_array().unwrap();
    assert_eq!(surfaces.len(), 29);
    for row in surfaces {
        assert_eq!(row["sample_over_candidate_seat"], true);
        near(
            number(&row["authored_height_m"]),
            number(&row["surface_height_m"]),
            "legacy visual seat height",
        );
    }
}
