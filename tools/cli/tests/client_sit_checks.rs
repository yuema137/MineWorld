//! S34-e's headless sitting checks run for real: the shared walk-then-sit chain
//! (`clients/shared/checks/sit_chain_check.gd`, I-e-3 and the SD-c3-5 row), the shared pose and
//! depiction loader with its exact legacy corpus and format-2 validation (`sit_pose_check.gd`,
//! S34-B), and the 2D seated sprite (`clients/2d/scripts/harness/seated_sprite_check.gd`, SD-e-4); and
//! the 3D client's seat measurement, equal wherever a body is measured
//! (`clients/3d-spike/scripts/checks/seat_measure_check.gd`, PR S34-f §15 session 8). Other headless client
//! checks live here too, so that they need no test target of their own.
//!
//! A check passes only when Godot exits cleanly AND prints its PASS line, and no script error was
//! printed: a parse error can end a script run with exit code 0. A check that needs a cast body prints `SKIP` in a
//! checkout without the cast's LFS files. In CI that is a failure (#720): a passing test's output is not shown, so a
//! check that measured nothing would read as green. One real body, `nils-aaltonen`, is enough for all of them.
//!
//! ```text
//! cargo test -p mineworld-cli --test client_sit_checks -- --ignored --test-threads=1
//! ```

mod godot2d;
// `godot2d::worlds` reads saves through it.
mod headless;
mod support;

use std::process::Command;

const SHARED: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../../clients/shared");
const TWO_D: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../../clients/2d");
const THREE_D: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../../clients/3d-spike");

/// Imports `project`, runs `script` in it headless and asserts the run printed `pass_line`.
fn run(project: &str, script: &str, pass_line: &str) {
    run_with(&[], project, script, pass_line);
}

/// [`run`], with options for the engine itself.
fn run_with(engine: &[&str], project: &str, script: &str, pass_line: &str) {
    let binary = godot2d::godot();
    let imported = Command::new(&binary)
        .args(["--headless", "--path", project, "--import"])
        .output()
        .expect("godot runs");
    assert!(imported.status.success(), "{project} imports");
    let done = Command::new(&binary)
        .args(["--headless", "--path", project])
        .args(engine)
        .args(["--script", script])
        .output()
        .expect("godot runs");
    let out = format!(
        "{}{}",
        String::from_utf8_lossy(&done.stdout),
        String::from_utf8_lossy(&done.stderr)
    );
    for line in out.lines() {
        eprintln!("[{script}] {line}");
    }
    assert!(done.status.success(), "{script} exits cleanly");
    assert!(
        !out.contains("SCRIPT ERROR"),
        "{script} printed a script error"
    );
    assert!(!out.contains("[FAIL]"), "{script} reported a failed case");
    godot2d::no_skip(script, &out);
    assert!(
        out.lines().any(|l| l.starts_with(pass_line)),
        "{script} printed no `{pass_line}` line"
    );
}

/// #720: a skipped case fails in CI however the line is written, and only there; any other output passes.
#[test]
fn a_skipped_case_fails_in_ci_and_only_there() {
    let judged = |out: &str, ci: bool| {
        std::panic::catch_unwind(|| godot2d::judge_skips("a check", out, ci)).is_ok()
    };
    for skip in ["SKIP cast body: none", "SKIP: none", "  SKIPPED none"] {
        let out = format!("a check: 1 case\n{skip}\na check: PASS");
        assert!(!judged(&out, true), "{skip:?} passed in CI");
        assert!(
            judged(&out, false),
            "{skip:?} failed on a developer's machine"
        );
    }
    assert!(judged("a check: nothing to SKIP\na check: PASS", true));
}

#[test]
#[ignore = "starts Godot"]
fn the_shared_sit_chain_decides_nothing() {
    run(
        SHARED,
        "res://checks/sit_chain_check.gd",
        "sit_chain_check: PASS",
    );
}

#[test]
#[ignore = "starts Godot"]
fn the_shared_pose_keeps_legacy_outputs_and_validates_vectors() {
    run(
        TWO_D,
        "../shared/checks/sit_pose_check.gd",
        "sit_pose_check: PASS",
    );
}

#[test]
#[ignore = "starts Godot"]
fn the_2d_seated_sprite_draws_every_mode() {
    run(
        TWO_D,
        "res://scripts/harness/seated_sprite_check.gd",
        "seated_sprite_check: PASS",
    );
}

/// PR S34-f §15 session 8: the 3D client measures a seat for a body (its reach, grounded hips-over-seat and
/// hip flexion over the played clips, which decide `cut`) the same on a pavement, with one foot on it, with no
/// floor and beyond the foot grounding's camera distance as in the seat gate's surroundings.
#[test]
#[ignore = "starts Godot"]
fn the_3d_client_measures_a_seat_the_same_wherever_the_body_stands() {
    run(
        THREE_D,
        "res://scripts/checks/seat_measure_check.gd",
        "seat_measure_check: PASS",
    );
}

/// PR S34-f §15 session 14 (CI lane's A/B): the seat gate never passes a body it did not build: a cast body whose
/// files are Git LFS pointers is reported missing by name, never dropped.
#[test]
#[ignore = "starts Godot"]
fn the_seat_gate_fails_a_body_it_could_not_build() {
    run(
        THREE_D,
        "res://scripts/checks/seat_bodies_check.gd",
        "seat_bodies_check: PASS",
    );
}

/// PR S34-f §15 session 14 (red team, final review R1): a person nobody sits or stands plays its locomotion,
/// standing and walking (the state machine leaves `Start` for `move`; the body is drawn off its rest).
#[test]
#[ignore = "starts Godot"]
fn a_standing_and_a_walking_person_animate() {
    run(
        THREE_D,
        "res://scripts/checks/stand_animates_check.gd",
        "stand_animates_check: PASS",
    );
}

/// PR S34-f §15 session 14 (red team R1): a seated person told to stand and leave in the same moment stands up
/// first, then walks into the door; the node does not move while the getting-up clip plays.
#[test]
#[ignore = "starts Godot"]
fn a_seated_person_leaving_stands_up_before_walking() {
    run(
        THREE_D,
        "res://scripts/checks/leave_rising_check.gd",
        "leave_rising_check: PASS",
    );
}

/// #981: the held first-person eye does not sink below its seated height and come back up while the body is raised onto
/// a stool in one frame, nor on a chair, sitting down or standing up.
#[test]
#[ignore = "starts Godot"]
fn the_held_eye_does_not_sink_below_its_seated_height() {
    // a drawn frame every 1/240 s whatever the machine's speed: the way onto the stool takes 0.2 s
    run_with(
        &["--fixed-fps", "240"],
        THREE_D,
        "res://scripts/checks/held_eye_check.gd",
        "held_eye_check: PASS",
    );
}

/// #984 (ARC-50): a correction puts the player's body where the world holds it at once, also past a table or a person;
/// only the drawing catches up, and it never reaches into either.
#[test]
#[ignore = "starts Godot"]
fn a_correction_moves_the_body_at_once_and_draws_it_after() {
    run_with(
        &["--fixed-fps", "60"],
        THREE_D,
        "res://scripts/checks/glide_check.gd",
        "glide_check: PASS",
    );
}

/// #1016: a person's feet stay out of a plain floor while they stop and walk on, whether the figures change the gait
/// after the body's animation, as in the client, or before it.
#[test]
#[ignore = "starts Godot"]
fn a_stopping_and_starting_person_keeps_their_feet_out_of_the_floor() {
    run_with(
        &["--fixed-fps", "144"],
        THREE_D,
        "res://scripts/checks/gait_order_check.gd",
        "gait_order_check: PASS",
    );
}

/// #1016: after a change of gait the arms' limit lets the new clip's first pose through, and limits again from then on.
#[test]
#[ignore = "starts Godot"]
fn a_change_of_gait_passes_the_limit_and_nothing_else_does() {
    run_with(
        &["--fixed-fps", "60"],
        THREE_D,
        "res://scripts/checks/gait_limit_check.gd",
        "gait_limit_check: PASS",
    );
}

/// #1020: no joint of a drawn person turns faster in a frame than a human joint can, or than the clip turns it.
#[test]
#[ignore = "starts Godot"]
fn no_joint_turns_faster_than_a_persons() {
    for fps in ["60", "144"] {
        run_with(
            &["--fixed-fps", fps],
            THREE_D,
            "res://scripts/checks/joint_speed_check.gd",
            "joint_speed_check: PASS",
        );
    }
}

/// #1020: a person who walks over a step, either way, up or down, has neither a foot in it nor both feet off the ground
/// for longer than today, and is not lifted when it is put beside one.
#[test]
#[ignore = "starts Godot"]
fn a_walk_over_steps_keeps_the_feet_on_them() {
    for fps in ["60", "144"] {
        run_with(
            &["--fixed-fps", fps],
            THREE_D,
            "res://scripts/checks/step_walk_check.gd",
            "step_walk_check: PASS",
        );
    }
}

/// #699: the head lags behind the body by the game's time, by the reviewed length at any frame rate, and goes on from its
/// pose after a seat. At 90 frames a second its spans are no whole number of frames (#1139).
#[test]
#[ignore = "starts Godot"]
fn the_heads_lag_goes_by_the_games_time() {
    for fps in ["60", "90", "144"] {
        run_with(
            &["--fixed-fps", fps],
            THREE_D,
            "res://scripts/checks/head_lag_check.gd",
            "head_lag_check: PASS",
        );
    }
}

/// #1121: no drawn frame moves a person's hips or hands by a jump while they sit down on a chair or a stool, sit and get
/// up: the body starts where the clip starts, and the arms' standing correction goes with the cross-fade.
#[test]
#[ignore = "starts Godot"]
fn sitting_down_and_getting_up_draws_no_jump() {
    run_with(
        &["--fixed-fps", "60"],
        THREE_D,
        "res://scripts/checks/sit_jumps_check.gd",
        "sit_jumps_check: PASS",
    );
}

/// #930: the player's body walks to a seat and turns before it sits, stops when the player asks to stand, and is at the sit
/// point in the moment it is let go. A `stand` that is refused or lost is asked again at the next press (#1071).
#[test]
#[ignore = "starts Godot"]
fn the_players_way_to_a_seat_and_back() {
    run_with(
        &[],
        THREE_D,
        "res://scripts/checks/seat_way_check.gd",
        "seat_way_check: PASS",
    );
}

/// #1199, #1180: begun in any place and walked through from there, each recorded world and a town with doors at three heights
/// has every place at the same point, and the street's floor on its drawn ground.
#[test]
#[ignore = "starts Godot"]
fn every_place_lies_at_one_point_in_every_game() {
    run_with(
        &[],
        THREE_D,
        "res://scripts/checks/same_places_check.gd",
        "same_places_check: PASS",
    );
}

/// #1180: put on the street's pavement or on a slope by the world, the player stands on the ground drawn there at once.
#[test]
#[ignore = "starts Godot"]
fn a_player_put_somewhere_stands_on_the_ground_there() {
    run_with(
        &[],
        THREE_D,
        "res://scripts/checks/player_placed_check.gd",
        "player_placed_check: PASS",
    );
}

/// #1070: a movement key held while the player gets up: no frame puts the player back, near a server and far from it, on a
/// seat left by the recorded clip and on seats left in one frame.
#[test]
#[ignore = "starts Godot"]
fn getting_up_with_a_key_held_never_goes_back() {
    run_with(
        &["--fixed-fps", "60"],
        THREE_D,
        "res://scripts/checks/stand_up_check.gd",
        "stand_up_check: PASS",
    );
}

/// #1104: when the connection ends for good, the one line the player reads says so, and what became of each request and of a
/// typed line that waited (`clients/3d-spike/scripts/checks/connection_end_check.gd`).
#[test]
#[ignore = "starts Godot"]
fn the_3d_player_is_told_what_the_end_of_the_connection_left_open() {
    run(
        THREE_D,
        "res://scripts/checks/connection_end_check.gd",
        "connection_end_check: PASS",
    );
}

/// #784: the recorded sitting clips are played by the seat states only, and those are entered by the seat's transitions.
#[test]
#[ignore = "starts Godot"]
fn sitting_clips_are_played_from_the_seat_states_only() {
    run_with(
        &[],
        THREE_D,
        "res://scripts/checks/seat_clips_check.gd",
        "seat_clips_check: PASS",
    );
}

/// #1012: a low solid the world discloses stops the player's body, also from a step beside it, walking and jogging; the
/// camera still meets it at its own height only.
#[test]
#[ignore = "starts Godot"]
fn a_low_solid_stops_the_body() {
    run_with(
        &["--fixed-fps", "60"],
        THREE_D,
        "res://scripts/checks/low_solid_check.gd",
        "low_solid_check: PASS",
    );
}

/// PR CC-d §5 c5 (ARC-393): the 2D bubble lasts its line's speaking time at the clock's scale, within a frame at
/// scales 1 and 12 (M-6(c)), and a line typed while talk is offered `busy` is held and sent only when talk is
/// re-offered (`clients/2d/scripts/harness/speech_check.gd`). Kept here, beside the other headless client checks,
/// rather than in a new test target, which would change `scripts/ci_godot.py`.
#[test]
#[ignore = "starts Godot"]
fn the_2d_bubble_lasts_its_line_and_a_held_line_waits_for_the_offer() {
    run(
        TWO_D,
        "res://scripts/harness/speech_check.gd",
        "speech_check: PASS",
    );
}

/// #858: the 2D walker at a doorway, a real key held, against a stand-in server that answers after a delay: let in at the
/// first request, asking every few seconds when refused, drawn outside meanwhile, slantwise too
/// (`clients/2d/scripts/harness/walker_doors_check.gd`).
#[test]
#[ignore = "starts Godot"]
fn a_held_key_waits_before_a_refused_doorway_in_2d() {
    run(
        TWO_D,
        "res://scripts/harness/walker_doors_check.gd",
        "walker_doors_check: PASS",
    );
}

/// #1108: while a menu is open the arrow keys move through its entries and do not walk the player; the letters do walk
/// (`clients/2d/scripts/harness/menu_arrows_check.gd`).
#[test]
#[ignore = "starts Godot"]
fn the_arrow_keys_belong_to_an_open_menu_in_2d() {
    run(
        TWO_D,
        "res://scripts/harness/menu_arrows_check.gd",
        "menu_arrows_check: PASS",
    );
}

/// #1050: held keys walk on at every time scale the host offers, and ask within the server's published numbers
/// (`clients/2d/scripts/harness/key_reports_check.gd`).
#[test]
#[ignore = "starts Godot"]
fn held_keys_report_within_the_servers_numbers_in_2d() {
    run(
        TWO_D,
        "res://scripts/harness/key_reports_check.gd",
        "key_reports_check: PASS",
    );
}

/// #857: the 3D body's hold at a doorway, step by step without a server: a step out is taken back until it is let across,
/// one request at a time; a new press asks at once, and a refusal of the press before does not count against it; after a
/// connection lost meanwhile the same door is asked for again (`clients/3d-spike/scripts/checks/doorway_hold_check.gd`).
#[test]
#[ignore = "starts Godot"]
fn the_3d_body_waits_at_a_doorway_until_it_is_let_across() {
    run(
        THREE_D,
        "res://scripts/checks/doorway_hold_check.gd",
        "doorway_hold_check: PASS",
    );
}

/// #719: a renderer that names a decoration its pack has no picture for: the 2D town is drawn without it, again after the
/// layout changes, and it is said once (`clients/2d/scripts/harness/missing_dressing_check.gd`).
#[test]
#[ignore = "starts Godot"]
fn a_missing_decoration_is_left_out_and_said_once_in_2d() {
    run(
        TWO_D,
        "res://scripts/harness/missing_dressing_check.gd",
        "missing_dressing_check: PASS",
    );
}

/// PR CC-d §5 c5: the 3D caption of a heard line lasts its speaking time at the clock's scale, and the talk line
/// holds a line while talk is offered `busy` (`clients/3d-spike/scripts/checks/caption_check.gd`).
#[test]
#[ignore = "starts Godot"]
fn the_3d_caption_lasts_its_line_and_the_talk_line_waits_for_the_offer() {
    run(
        THREE_D,
        "res://scripts/checks/caption_check.gd",
        "caption_check: PASS",
    );
}

/// The texts of a drawn sign stand apart, and a departures board's texts stay on it
/// (`clients/3d-spike/scripts/checks/sign_lines_check.gd`).
#[test]
#[ignore = "starts Godot"]
fn no_two_lines_of_a_sign_overlap() {
    run(
        THREE_D,
        "res://scripts/checks/sign_lines_check.gd",
        "sign_lines_check: PASS",
    );
}

/// #1030: a person who is no longer perceived is no longer drawn, also in a world where a place has no drawn door;
/// one who turns round in a doorway is drawn once (#1078)
/// (`clients/3d-spike/scripts/checks/leave_view_check.gd`).
#[test]
#[ignore = "starts Godot"]
fn a_person_who_leaves_the_view_is_gone_in_every_world() {
    run_with(
        &["--fixed-fps", "60"],
        THREE_D,
        "res://scripts/checks/leave_view_check.gd",
        "leave_view_check: PASS",
    );
}

/// #1080: a person who leaves the view while sitting down, seated or getting up comes back as somebody who walks, with
/// a drawn door near or none, and is drawn once at any moment (#1078)
/// (`clients/3d-spike/scripts/checks/leave_seat_check.gd`).
#[test]
#[ignore = "starts Godot"]
fn a_person_who_left_the_view_from_a_seat_comes_back_walking() {
    run_with(
        &["--fixed-fps", "60"],
        THREE_D,
        "res://scripts/checks/leave_seat_check.gd",
        "leave_seat_check: PASS",
    );
}

/// #1170: a resident who has got up, or sets off from standing, turns as fast as a person does, never in one frame
/// (`clients/3d-spike/scripts/checks/figure_turns_check.gd`).
#[test]
#[ignore = "starts Godot"]
fn a_resident_turns_as_fast_as_a_person() {
    run_with(
        &["--fixed-fps", "60"],
        THREE_D,
        "res://scripts/checks/figure_turns_check.gd",
        "figure_turns_check: PASS",
    );
}

/// #1149: on a slope a drawn rail falls with the ground, and so does what the camera meets of it
/// (`clients/3d-spike/scripts/checks/rail_slope_check.gd`).
#[test]
#[ignore = "starts Godot"]
fn a_rail_on_a_slope_falls_with_the_ground() {
    run(
        THREE_D,
        "res://scripts/checks/rail_slope_check.gd",
        "rail_slope_check: PASS",
    );
}

/// #1181: every seat the client draws lies where it was measured, whatever else its scripts, models and bindings change.
#[test]
#[ignore = "starts Godot"]
fn every_seat_is_drawn_where_it_was_measured() {
    run(
        THREE_D,
        "res://scripts/checks/seats_drawn_check.gd",
        "seats_drawn_check: PASS",
    );
}

/// #1149: a place's floor is flat and the terrain drawn there need not be: every furnishing and every scattered
/// boulder of Lakeside stands on the ground drawn under it. #1009: in five worlds, wherever a body can stand, the floor
/// that is drawn is the ground, within 3 mm
/// (`clients/3d-spike/scripts/checks/things_on_ground_check.gd`).
#[test]
#[ignore = "starts Godot"]
fn what_lakeside_draws_stands_on_the_ground_under_it() {
    run(
        THREE_D,
        "res://scripts/checks/things_on_ground_check.gd",
        "things_on_ground_check: PASS",
    );
}

/// #973: a closed house door that is opened as a passage (3D-UP R-1) leaves the wall beside it solid to the
/// camera and the pointing ray, and the pack's place art keeps its drawn steps recognisable as steps
/// (`clients/3d-spike/scripts/checks/shell_door_walls_check.gd`).
#[test]
#[ignore = "starts Godot"]
fn the_wall_beside_an_opened_house_door_stays_solid() {
    run(
        THREE_D,
        "res://scripts/checks/shell_door_walls_check.gd",
        "shell_door_walls_check: PASS",
    );
}

/// #1143: beside a doorway the third-person cameras stay on the player's side of the wall, and shorten their boom in
/// small steps when the player turns or walks towards an edge
/// (`clients/3d-spike/scripts/checks/camera_doorway_check.gd`).
#[test]
#[ignore = "starts Godot"]
fn the_camera_beside_a_doorway_stays_with_the_player() {
    run(
        THREE_D,
        "res://scripts/checks/camera_doorway_check.gd",
        "camera_doorway_check: PASS",
    );
}

/// #1149: a piece drawn by repeating a model, as Lakeside's bread racks, stays on the footprint the world gives it, and
/// what stands on it stands on a board (`clients/3d-spike/scripts/checks/furniture_runs_check.gd`).
#[test]
#[ignore = "starts Godot"]
fn a_run_of_furniture_stays_on_its_footprint() {
    run(
        THREE_D,
        "res://scripts/checks/furniture_runs_check.gd",
        "furniture_runs_check: PASS",
    );
}

/// #1217: the model the pack binds to a round table leaves room for the knees and stands as the data says, in a world
/// that is none of the bundled ones (`clients/3d-spike/scripts/checks/table_room_check.gd`).
#[test]
#[ignore = "starts Godot"]
fn a_round_table_of_any_world_leaves_room_for_the_knees() {
    run(
        THREE_D,
        "res://scripts/checks/table_room_check.gd",
        "table_room_check: PASS",
    );
}

/// #1074: every text in the 3D panels reaches WCAG 2.2's 4.5:1 over the brightest view, and no panel covers a
/// status line, leaves the view or covers another, and the message gives way to all of them
/// (`clients/3d-spike/scripts/checks/hud_panels_check.gd`).
#[test]
#[ignore = "starts Godot"]
fn the_3d_panels_can_be_read_and_cover_no_status_line() {
    run(
        THREE_D,
        "res://scripts/checks/hud_panels_check.gd",
        "hud_panels_check: PASS",
    );
}

/// Every row of a long notice on the 2D board starts at the same place; the 3D board's case is in `hud_panels_check`
/// (`clients/2d/scripts/checks/board_rows_check.gd`).
#[test]
#[ignore = "starts Godot"]
fn a_long_notice_is_set_in_evenly_in_2d() {
    run(
        TWO_D,
        "res://scripts/checks/board_rows_check.gd",
        "board_rows_check: PASS",
    );
}

/// #1082: the status line repeats no word, no act is worded with a gap, and a place has the world's
/// name (`clients/3d-spike/scripts/checks/hud_words_check.gd`).
#[test]
#[ignore = "starts Godot"]
fn the_3d_words_name_things_and_leave_no_gap() {
    run(
        THREE_D,
        "res://scripts/checks/hud_words_check.gd",
        "hud_words_check: PASS",
    );
}

/// #1082: a menu that draws itself anew takes no key from a line or a price that is being typed, and Enter does
/// only an act the player went to (`scripts/checks/menu_keys_check.gd` in each client).
#[test]
#[ignore = "starts Godot"]
fn enter_does_only_an_act_the_player_went_to() {
    for client in [TWO_D, THREE_D] {
        run(
            client,
            "res://scripts/checks/menu_keys_check.gd",
            "menu_keys_check: PASS",
        );
    }
}

/// The entries about a ballot say what is chosen, in both languages (`clients/shared/checks/ballot_words_check.gd`).
#[test]
#[ignore = "starts Godot"]
fn a_ballots_choices_can_be_told_apart() {
    run(
        SHARED,
        "res://checks/ballot_words_check.gd",
        "ballot_words_check: PASS",
    );
}

/// #1021: under real key events both questions of a notice take typing, one Esc closes the typed line, and what
/// was typed is kept (`clients/shared/checks/typed_line_check.gd`).
#[test]
#[ignore = "starts Godot"]
fn the_typed_line_takes_real_keys() {
    run(
        SHARED,
        "res://checks/typed_line_check.gd",
        "typed_line_check: PASS",
    );
}

/// #1169: on every seat height of every world the body is on the seat, not over it, with hanging feet where the legs do
/// not reach the floor (`clients/3d-spike/scripts/checks/seat_hang_check.gd`).
#[test]
#[ignore = "starts Godot"]
fn nobody_hangs_over_a_seat() {
    run_with(
        &["--fixed-fps", "60"],
        THREE_D,
        "res://scripts/checks/seat_hang_check.gd",
        "seat_hang_check: PASS",
    );
}

/// #1169: whoever sits on a stool of the café has free legs and arms at the drinks ledge, the slab drawn there is the
/// world's solid, and the stools face as the people on them (`clients/3d-spike/scripts/checks/stool_room_check.gd`).
#[test]
#[ignore = "starts Godot"]
fn whoever_sits_at_the_drinks_ledge_has_room() {
    run_with(
        &["--fixed-fps", "60"],
        THREE_D,
        "res://scripts/checks/stool_room_check.gd",
        "stool_room_check: PASS",
    );
}

/// "Inside a drawn thing" is its winding number over a half, one rule for every check: a closed box, one without its
/// bottom, two parts that overlap, a point under a table's top, an open sheet
/// (`clients/3d-spike/scripts/checks/drawn_inside_check.gd`).
#[test]
#[ignore = "starts Godot"]
fn inside_a_drawn_thing_is_its_winding_number() {
    run(
        THREE_D,
        "res://scripts/checks/drawn_inside_check.gd",
        "drawn_inside_check: PASS",
    );
}
