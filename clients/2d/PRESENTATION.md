# What a 2D Presentation Pack contains for `mineworld-2d`

**Audience:** coding agents writing or changing a Presentation Pack for the 2D reference client, or
the client's loader. A specification, not an introduction; [`README.md`](README.md) is the
orientation.
**Authority:** [`docs/DECISIONS.md`](../../docs/DECISIONS.md) `ARC-46` (roles and bindings), `ARC-45`
(how a town is laid out and dressed), `DEP-16` (the file format), `ARC-14` (the default style).
[`docs/MODULE_SPEC.md`](../../docs/MODULE_SPEC.md) §6.1 names the two files; this document specifies
their contents for this client. The loader is `scripts/presentation.gd`; where this document and the
loader disagree, that is a defect to be recorded and fixed, never left.

---

## 1. Selecting a pack

```text
--presentation=<dir>     a pack directory, absolute or relative to the repository root
--presentation=none      no pack: everything is drawn plainly (§6)
(absent)                 presentation/mineworld-default/2D
--variant=<set>          a binding set of that pack (§3); absent: the pack's default_set
--root=<dir>             the folder that stands for the repository root (absolute); absent: the
                         checkout two levels above the client's project folder
```

**`--root` exists for exported clients** (S23, `docs/DECISIONS.md` ARC-80). In an export `res://` is
inside a pack and has no folder on disk, so "relative to the repository root" cannot be computed from the
project's location. A bundle mirrors the repository's relative paths under its `runtime/` folder
(`runtime/presentation/mineworld-default/2D/…`), and its launcher passes `--root=<runtime folder>`; a
relative `--presentation=` is then resolved against it. An absolute `--presentation=` ignores `--root`. A
run from a checkout (`./mineworld-2d`, every harness) passes no `--root` and behaves exactly as before. The
shared text module honours the same argument for its catalogs and font (`clients/shared/SETTINGS.md` §2).

The pack is read **at runtime, from disk**. It is never imported into the client's Godot project, has
no `.import` sidecars, and contains no GDScript. Images are read with `Image.load_from_file` (PNG) and
`Image.load_svg_from_buffer` (SVG, rasterized at the sprite's own scale × 2 so edges stay clean);
shaders are compiled from their source text. A file the pack names and does not contain is a load
error naming the file, and the client then draws that role plainly — it never stops the world from
being shown.

## 2. The file format

Both files are YAML documents written in **YAML's JSON-compatible subset**: a single JSON object, so any
YAML tool reads them and Godot's built-in `JSON` parser reads them too (`DEP-16`). No comments — this
document is where they are explained. Every file path in them is relative to the pack directory and
uses `/`. Unknown keys are ignored with a warning, so a newer pack degrades rather than fails.

## 3. `assets/asset_bindings.yaml`

```json
{
  "format": 1,
  "default_set": "town",
  "sprites": {
    "<sprite id>": { "file": "art/…", "anchor": [ax, ay], "scale": k, "ink": "none|veg|shop|prop",
                     "door": [dx, dy] }
  },
  "sets": {
    "<set>": { "extends": "<set>", "roles": { "<role>": "<sprite id>" } }
  }
}
```

- **`sprites`** — every drawable image once. `anchor` is the pixel, in the image as stored, that stands
  on the ground: the painter's sort and the position both use it. `scale` is the draw scale; the
  default pack's generated sprites are cut so that pixel height = height in metres × 64, hence `0.5`
  at 32 px per metre. `ink` selects the contour strength of `renderer/godot.yaml`'s `ink` effect
  (`none` for art that carries its own line). `door`, optional and only meaningful on a façade, is the
  pixel at the foot of the drawn door: a façade is placed so that this pixel, not the anchor, lands on
  the disclosed doorway. A sprite without one is placed by its anchor. A file with only `file` is a
  texture (`texture:*` roles). `height_m`, optional, is the real height the image was normalized to;
  the scripted checks use it to confirm a sprite is drawn at its intended size (step-13 AC-W12), and
  the seated fallback uses it to locate the hip line.
- **Directional sprites** are four ids sharing a base: `<base>_front`, `<base>_front_b`, `<base>_back`,
  `<base>_back_b` (two stride poses per view). A role bound to a base resolves to whichever exist; a
  sprite with no `_back` is shown from the front only, and with no `_b` pose the gait is a bob only.
  Each view is drawn turned toward the screen's right (`faces: right`, the default); a view drawn
  turned left says `faces: left`, and the client mirrors it. The client then turns the whole figure
  with its travel, so all four views of a person face the same way. Example: the stride poses of one
  walk away from the viewer are `gen_c_back` (drawn turned left, so `faces: left`) and `gen_c_back_b`
  (drawn turned right); without the key the figure would swap sides at every stride.
  Facing is decided from travel, not from one frame's step: the client turns a figure only after it
  has travelled 0.25 m, and turns it left or right only when that travel runs clearly sideways on the
  screen. A world that puts a body a little short of a stride (a solid in the way) therefore never
  mirrors the figure for a frame.
- **Walk sheet** (optional, PR vf-2d-walk-cycle). A fifth id on the same base, `<base>_walk`, is one
  atlas of the whole walk. It carries `file`, `anchor`, `scale`, `ink` and `height_m` like any sprite,
  plus `sheet`:
  `{ "cell": [w, h], "columns": 13, "views": ["down", "down_right", "right", "up_right", "up"],
  "frames_per_cycle": 12, "cycle_m": 1.417 }`. The atlas has one row per entry of `views` and one
  column per frame; every cell is `cell` pixels and `anchor` is the floor point in every cell.
  Column 0 is the standing frame; columns 1…`frames_per_cycle` are one leg cycle, starting at the
  largest left-foot-forward stride. A view's name is the direction of travel it shows on screen, drawn
  turned to the screen's right: `down` walks straight toward the viewer, `right` is a profile, `up`
  walks straight away. When a role's base has a walk sheet, the client draws the person from it and
  not from the four stride sprites: eight facings (the five views, and `down_right`, `right`,
  `up_right` mirrored for the leftward ones), the column chosen by distance walked
  (`1 + floor(fract(walked_m / cycle_m) × frames_per_cycle)`, so a planted foot stays planted at any
  pace), and the standing frame once the person has stood still for 0.4 s. A facing changes only when
  the travel (gathered over 0.25 m) leaves 30° of the current facing's direction, and a walk straight
  up or down the screen keeps the side it had. Example: the default pack's `cast_vera-lindgren_walk`
  is `art/cast/vera-lindgren_walk.webp`, 5 rows × 13 columns, rendered by
  `cast.py walk-sheets` from the 3D client's own `Stand` and `Walk` poses.
- **Seated sheet** (S34-e). Optional `<base>_seated` is a one-column atlas with the walk
  sheet's five named views, an `anchor` at the floor under the pelvis and `seat_height_m`
  naming the surface it was rendered on. The client selects the disclosed facing and raises
  the image by `(depicted height − sheet height) × projection pixels per metre`.
  Without a seated sheet it crops the standing frame at the hip, 0.530 × `height_m` above
  the floor anchor (Drillis and Contini 1966, via Winter, fourth edition, Fig. 4.1). When
  stature is absent, 0.530 × the frame's opaque height supplies that offset. The cropped
  hip lies on the depicted seat surface. Plain shapes remain unchanged at the pelvis.
  No gait, bob or rock plays while seated. Names, participation markers, Zz and price tags
  follow the changed figure height; standing restores the prior travel facing.
- **`sets`** — `ARC-14`'s variants. A set's `roles` override the set it `extends`; a role bound
  nowhere in the chain is unbound (§6). `default_set` names the set used without `--variant`.

### 3.1 The roles the client asks for

| Role | Meaning | Chosen how |
| --- | --- | --- |
| `look:<key>` | the Person whose disclosed `look` (the `appearance` System Pack's component, `ARC-91`) is `<key>`, the observer included | the person's disclosed `look`; asked before `player` and `person:<n>` (`ARC-92`) |
| `player` | the Person this client controls, when no `look:<key>` role binds its look | the observer's look is undisclosed or unbound |
| `person:<n>`, n = 0, 1, … | the cast; the client uses as many as the set binds contiguously from 0 | a stable hash of the person's id **string**, modulo the cast size |
| `facade:<tag>[+<tag>…]` | the outside of a place whose tags include every named tag | the most specific bound key the place matches (below); `facade:station+landmark` beats `facade:station` |
| `facade:unknown:<n>` | a place not yet visited in this instance (`ARC-45` point 3), or a visited place none of whose tags is bound | the stable hash of the place's id string |
| `prop:<name>` | anything `renderer/godot.yaml` places: dressing, fittings, edge planting | named by that file |
| `texture:floor`, `texture:paper` | the interior floor tile; the paper tooth of the `grade` effect | named by that file |
| `furnishing.<kind>` | a furnishing the world discloses with its place (`ARC-307`, `docs/CORE_CONCEPTS.md` §6.5), drawn at its `at` over its solids' footprints, in the view of its sprite that faces nearest its `facing` when the sprite states `front_md` (below), else mirrored when it faces screen-left | the furnishing's kind, then each shorter `.`-prefix (`furnishing.chair.painted` → `furnishing.chair`); none bound: its solids' footprints as filled shapes (§6) |
| `object.<shape>` (`object.ball`, `object.box`) | a loose object the world lists with its place (the `bodies` System Pack's `loose-objects`, `ARC-342`), drawn at its `at` and moved along each `object-moved` path | the object's disclosed shape, never its id; bound: that sprite scaled to the footprint's drawn width; none bound: plain drawing (§6) |

**A furnishing sprite's orientation (S34-c2).** A sprite may state `front_md`, the plan facing (millidegrees,
`docs/CORE_CONCEPTS.md` §6.1) its drawn front faces. It may also name a `reverse` sprite: the same piece
seen from its other side, whose front faces `front_md` + 180 000. The `reverse` may be its own id for a
piece that looks the same from both sides, such as `bench_backless`. `bench_backed` (`front_md` 0: `bench.svg` draws the back on the seat's south edge) and its reverse `bench_backed_reverse` (derived, `art/PROVENANCE.md`) draw Lakeside's `bench.platform`. On this projection a mirror swaps the
plan's x and y, and the plan's +y is south, so a mirrored view faces 270 000 − its front (a north-facing view
mirrored faces west). The client draws a furnishing with whichever
of these two to four views faces nearest the furnishing's disclosed `facing`. A long piece therefore lies
along its footprint whichever way it faces. A sprite without `front_md` keeps the old rule (mirrored when
the facing points screen-left). The choice is presentation only: it reads the disclosed facing and
decides nothing.

A role the client asks for that the set does not bind is drawn plainly. The client never asks for a
role by a world key (`alice`, `cafe`), only by tag, disclosed component value (`look:<key>`), index or
hash.

**Tag set keys (`ARC-196`).** A `facade:` role, and an `interiors`, `outdoor` or `facades` key of §4,
names one tag or several joined by `+`. A place matches a key when it carries every named tag. Of the
keys a place matches, the one naming the most tags wins; among equals, the one whose first tag comes
first in the place's own tag order. `*` and `facade:unknown:<n>` are never matched this way. Example:
with `facade:station` and `facade:station+landmark` bound, a hall tagged `[station, public, landmark]`
is drawn as the depot and one tagged `[station, public]` as the halt, whatever order the world lists
the tags in.

**Stateful roles (`ARC-108`, `ARC-196`).** A fitting with a `state` (§4) is drawn by `<role>:<value>`,
the value taken from the station fixture state (`open` or `shut`), falling back to `<role>`. A
furnishing kind the pack's `furnishings.states` names does the same: `furnishing.kiosk:open`,
`furnishing.kiosk:shut`, then `furnishing.kiosk`.

A person is drawn by the first of these that the set binds (`ARC-92`, the same order as the 3D
client's):

    look:<key>     the person's disclosed look
    player         the observer, when its look is unbound
    person:<n>     anyone else, by the stable hash of the id string
    (none)         plain drawing (§6)

**Status (2026-10-18).** The client asks for `look:<key>` first (`people.gd` `role_for`; PR VF-PID,
`.structured-coding/plans/mvp0/pr-vf-person-identity.md`). Until S26-e renders each cast member's own
sprite, the default pack binds every look to the generic sprite closest to that person's casting brief
(operator question Q-PID-1).

## 4. `renderer/godot.yaml`

```json
{
  "format": 1,
  "projection": { "kind": "isometric", "px_per_metre": 32 },
  "camera": { "zoom": 1.55 },
  "clear_color": "#rrggbb",
  "palette": { "<name>": "#rrggbb" },
  "effects": {
    "grade": { "shader": "renderer/grade.gdshader", "paper": "texture:paper" },
    "ink":   { "shader": "renderer/ink.gdshader", "px": 1.35, "bite": { "veg": 0.08, "shop": 0.13, "prop": 0.24 } }
  },
  "ground": { "root_margin_m": 5.0, "land_margin_m": 60.0 },
  "facades": { "*": { "dressing": [ … ] }, "<tag>": { "dressing": [ … ] } },
  "outdoor": { "<tag>": { "width_m": w, "depth_m": d, "door_from_left_m": a, "dressing": [ … ] } },
  "interiors": {
    "*":     { "width_m": w, "depth_m": d, "door_from_left_m": a, "fittings": [ … ], "lights": [ … ] },
    "<tag>": { … }
  },
  "edges": { "roles": [ "prop:…" ], "rows": 3, "spacing_m": 3.9, "row_gap_m": 2.6 },
  "furnishings": { "states": { "<kind prefix>": "kiosk" | "window" } }
}
```

- **`projection`.** `isometric`: 2:1, a plan metre is `px_per_metre / 2` pixels along each screen
  diagonal, a metre of height `px_per_metre` pixels up; plan `+x` (east) runs down-right, plan north
  up-right. `plan`: north up, `px_per_metre` pixels per metre. The projection is presentation only:
  every request the client sends is computed in world millimetres before any projection (`I-5`).
- **`palette`.** Named colours for the drawn ground (`stone`, `stone_hi`, `stone_lo`, `joint`,
  `grass`, `grass_hi`, `grass_lo`, `wall`, `wall_lo`, `wall_side`, `wall_side_lo`, `cut`,
  `cut_edge`, `plinth`, `skirt`); a missing name falls back to the plain colour of §6.
- **Anchoring (`ARC-45` point 4).** Every placement is relative to a disclosed doorway: `along_m` along
  the frontage (positive to the right as seen from the street), `out_m` out into the place the
  doorway is disclosed from, `in_m` into the place it leads to. Which way "in" is follows from the
  doorway's position relative to the centre of the rectangle the root place's doorways span: a doorway
  north of that centre leads north, and so on along the dominant axis. A doorway that alone holds an
  end of the root place's long axis, between its two sides (more than 0.5 m inside each), leads
  outward along that axis (`ARC-196`): a station closing a street's west end runs west. Nothing is
  placed at an absolute coordinate or by a world key.
- **`facades`** — dressing outside each doorway, by the destination's most specific tag set key once
  known; `*` applies to every doorway, before the key's own list.
- **`outdoor`** — a destination tag drawn as open ground instead of a building (no façade, nothing
  lifts): its footprint and dressing. The footprint is decoration and is never enforced
  (`ARC-45` point 5).
- **`interiors`** — the footprint of the room behind a façade, drawn when the observer stands in that
  place (the cut-away: the façade fades out, walls stand on the far sides, stubs on the near sides):
  `width_m` along the frontage, `depth_m` inward, the doorway `door_from_left_m` from its left edge;
  `fittings` are `{ "role", "along_m", "in_m" }` measured from the doorway; `lights` are
  `{ "along_m", "in_m" }` pools of lamplight. `*` is used for a tag with no entry. Optional, all
  presentation (`ARC-196`):
  - a fitting's **`state`** (`kiosk` or `window`) draws it by `<role>:<value>` from the fixture state
    of `MineWorldStationState` (`ARC-108`), for the place the observer stands in; any other place's
    fittings show what nothing disclosed shows (shut);
  - a fitting's **`label`** writes a word over it: `board` reads "No service yet" (`sign.no_service`)
    until a `departures` record is disclosed, then one line per entry; `window` reads "Closed"
    (`sign.window_closed`) while the window is shut;
  - a fitting's **`flip`** (`true`) mirrors its sprite, so a piece drawn along one plan axis runs along
    the other (the platform's track runs north–south);
  - **`wall_m`** (default 2.8) is the height of the room's far walls; the near stubs are at most
    0.42 m; `0` draws a floor with no walls (an open platform uses 1.1).

  **A shaped room (`ARC-196`).** Once the observer has stood in a place whose observation carries
  `place-shape` (`bodies`), the room is drawn at that floor, not at `width_m` × `depth_m`, and a room
  entered from inside runs from its door toward the floor's middle. A place with no disclosed shape,
  and a façade seen from outside before it is entered, keep the spec's size.
- **`edges`** — planting beyond the root place's extent, so the town does not end at the edge of the
  frame: `rows` rows, `spacing_m` apart along each side, cycling through `roles`.

### 4.1 `events`: which facts the client shows, and how (PR 13e, `ARC-343`)

The server sends every observation the facts its observer learned since the previous frame
(`observation.events`, `server/PROTOCOL.md` §5.2). Which of them the 2D client shows, and how, is the
pack's choice, written here. The client names no event type: it reads this table.

```json
"events": {
  "bubble_seconds": 6.0,
  "bubble_min_seconds": 2.5,
  "notice_seconds": 5.0,
  "types": {
    "spoke":                  { "show": "bubble", "text": "utterance", "who": "speaker", "until": "until" },
    "group-activity-started": { "show": "notice" },
    "group-activity-ended":   { "show": "notice" },
    "joined-group-activity":  { "show": "notice" },
    "happening-began":        { "show": "notice" }
  }
}
```

- **`types`** maps an event type (the server's `event_type`, as `/status`'s `systems[].states` lists
  it) to how it is shown. `show` is `bubble` or `notice`. A type the table does not name is **not
  shown**. It is counted as skipped, never treated as an error (`PROTOCOL.md` §5.2: an unknown type is
  "something happened"). A pack with no `events` shows no bubble and no notice.
- **A bubble** is drawn over the person the payload field `who` names (an identity: a string, a whole
  number or a typed reference `{entity, …}`), or, when the table names no `who`, over the event's first
  subject (`subjects[0]` of the envelope). `spoke` needs `who`: conversation states the fact *about*
  its listener, so its first subject is the listener, not the speaker. Its text is the payload field `text` names (`payload.payload.<text>`). A newer bubble over the same person replaces it. When that person is
  not drawn, no bubble is drawn, and the fact is counted as skipped.
- **How long a bubble stays** (PR CC-d, `ARC-393`). A line takes speaking time in world time: `spoke` is
  stated at the line's start (the envelope's `at`) and carries `until`, the world second the line ends. An
  entry that names `until` (a payload field) is shown for
  `max(bubble_min_seconds, (until − at) ÷ time_scale)` wall seconds, `time_scale` being the hosted clock's
  scale from the latest `clock` frame (`PROTOCOL.md` §5.9; 1 before the first). So a 3 s line stays 3 s at
  scale 1, and at scale 12 a 60 s line stays 5 s and a 3 s line `bubble_min_seconds`. `bubble_min_seconds`
  (default 2.5, a positive number) is a presentation setting the 3D slice reads under the same key
  (`clients/3d-spike/PRESENTATION.md` §11); the shared rule is `clients/shared/hud/line_time.gd`
  (`MineWorldLineTime`). A fact whose payload carries no such field — a schema-1 `spoke` from before CC-d,
  which only replays of old evidence produce — and an entry that names no `until` stay `bubble_seconds`.
  Dividing by the scale is a unit conversion for drawing, never a rule.
- **A notice** is a short message in the toast column (`hud/toasts.gd`, kind `notice`), for
  `notice_seconds`. Its text is the wording key `ui.event.<event_type>` (§7) with the arguments `{who}`
  (the display names of every subject, joined with ", ") and every top-level string or whole-number
  field of the payload (so `{kind}` for an activity). A type with no such key shows the type made
  readable followed by `{who}`.
- **Once.** A fact is shown at most once per world instance, keyed by its `id`, across reconnects.
- **Not a rule.** The table changes what is drawn, never what is sent: no request depends on it
  (`I-5`). The server already decided who perceived the fact.

## 5. What a pack may not do

It may not decide whether anything is valid, reachable or allowed (`ART_DIRECTION.md` §19,
`ARC-47`); it may not position anything by a world's keys or coordinates (`ARC-45`); and the client
never derives a request from a pack value — a pack changes how the same requests look, never which
requests are sent (`I-5`, step-13 AC-W10).

There is no rule in wording either (§7, `ARC-70`): a message holds no number and no condition, and a
suggestion list is a suggestion, never a filter — what the player types is sent unchanged, and the
server decides whether it is valid.

## 6. Plain drawing, with no pack or an unbound role

A place's disclosed solids are always drawn on its floor (`scripts/scene/furnishings.gd`): a solid that
names a furnishing as a filled footprint (faint under a bound sprite), a solid that names none (the
room's shell) as an outline. So the 2D view shows every box a body meets, and a pack never places a
furnishing itself: `renderer/godot.yaml`'s `fittings` are for what the world does not disclose.

The loose objects of the observer's place are always drawn too (`scripts/scene/objects.gd`, `ARC-342`):
a ball as a disc of its disclosed radius, a box as its footprint rectangle, each with an ink edge, in
the people's depth order; a shape the client cannot read as a 0.2 m outline square, so nothing listed
is hidden. A moved object follows its `object-moved` path, 0.1 s per keyframe, and stops on `to`.

People are discs with a facing tick and their label; the player's disc is ringed; a façade is an
outlined block with a door mark; ground is flat colour; the projection is `plan`. Plain drawing is
complete enough to play: the scripted checks pass with `--presentation=none`.

## 7. Wording: `i18n/<locale>.po`

Every user-visible string of the client — menu entries, results, panel titles, the status line,
hints — is a **message key** looked up in the pack's wording (`docs/DECISIONS.md` `ARC-70`). The
wording is a standard **gettext** file per language, `i18n/<locale>.po`, UTF-8, read at runtime from
the pack directory and added to Godot's `TranslationServer`; it is never imported into the client
project. The pack ships `i18n/en.po` and `i18n/zh_Hans.po`; the player chooses the language in the
settings menu (S20, `clients/shared/SETTINGS.md` §6), live.

**Layers (S20).** The pack's wording is the middle of three layers, merged per key, the later winning:
the shared settings module's catalogs (`clients/shared/settings/locale/`: the keys both clients use,
among them every `action.*` and `reason.*` entry), then this pack's `i18n/`, then the player's
`user://locale/`. A pack entry that replaces a shared one is marked with the extracted comment
`#. override` (this pack overrides `action.move`, whose wording here describes clicking).
`tests/acceptance/tests/client_text.rs` holds every layer complete in `zh_Hans` and every override
marked. A language is offered when some layer gives it a `language.self_name`, so a `fr.po` in any
layer adds French with no code.

```text
msgid ""
msgstr ""
"Language: en\n"
"Content-Type: text/plain; charset=UTF-8\n"

msgid "action.talk"
msgstr "Talk to {target}"
```

**The file.** A header entry (`msgid ""`) whose `msgstr` carries a `Language:` line, then one
`msgid` / `msgstr` pair per key, each a double-quoted string (adjacent quoted lines concatenate, as
gettext defines). Comments (`#`) are allowed. `scripts/check_client_rules.py --check-pack DIR` parses
every `i18n/*.po` and reports by line: an unterminated or unpaired string, a missing `Language:`
header, a duplicate key, and an `action.*` or `reason.*` key that is not well formed.

**Key families.** Keys are built from data, so the client holds no action type or code to word it:

| Key | Meaning | Arguments |
| --- | --- | --- |
| `action.<type>` | a menu entry offering an action of that type (the server's action type id, e.g. `action.give`) | `{target}` the target's name; `{item}` the name of an entity the payload refers to |
| `action.<type>.done` | the result toast when that action was accepted | as above |
| `reason.<code>` | a rejection or unavailability code: a kernel reason (`too_far_away`, `busy`, …) or the first key of a system's dictionary code; also a protocol refusal or closing code (`seat_occupied`, `taken_over`, …, `PROTOCOL.md` §§5.5–5.6), shown on the join screen | none |
| `ui.*` | fixed interface text: the hint line, the status line, "walk to", "not supported by this client", "needs {metres} m", result framings, prompts | as each key's English shows |
| `panel.*` | the title of a panel showing an own component | none |
| `word.<word>` | a word a pack discloses for a need or a lateness level (`hungry`, `sleepy`, `warning`, and a need's own name such as `hunger`); an unworded word reads as itself (S35 N-e) | none |
| `place.<tag>` | a place's name on a doorway's label, by the first entry of the client's ordered table (`ticket-office`, `platform`, `station`, then `cafe`, `park`, `store`, `apartments`, `workplace`, `street`) whose tag the destination carries; in the shared catalogs | none |
| `sign.no_service`, `sign.window_closed` | a station's departures board with nothing disclosed, and its shut ticket window's plate (`ARC-108`); in the shared catalogs, shared with the 3D client (#476) | none |
| `ui.join.*` | the join screen (PR 13e): title, field labels, the Join and Take over buttons, "cannot reach {address}", "loading the people…" | as each key's English shows |
| `ui.seat.*` | seat messages (PR 13e): `ui.seat.hosted` and `ui.seat.connection` after a welcome that took the Person over (`{who}` the observer's display name), `ui.seat.ended` when the server ended the seat (`{reason}`, worded as `reason.<code>`) | as each key's English shows |
| `ui.event.<event_type>` | a notice for a fact the `events` table (§4.1) shows as a notice; built from data, so the client holds no event type | `{who}` the subjects' names; every top-level string or whole-number payload field by its name |
| `suggest.invite-kind` | suggestions offered when typing an activity kind, comma-separated | none |
| `format.*` | formats: `format.money.plain`, `.before`, `.after`, `.group_mark`, `.decimal_mark` (an amount in the currency the world discloses, written by the shared trade module, `clients/shared/TRADE.md` §3; S31-e retired 13b's `format.money`, which assumed two decimals), `format.clock` | `{amount}` the grouped number with its decimals, `{symbol}` the world's symbol |
| `trade.*`, `board.*` | the sale panel, the stall, price tags and the notice board (`clients/shared/TRADE.md` §5), in the shared layer | as each key's English shows |

Arguments are substituted after the lookup (`{name}` placeholders, Godot's `String.format`).

**The fallback.** A key the wording does not hold is shown as a readable form of its last part —
`reason.too_far_away` → "too far away", `action.ring` → "ring" — followed, for an action, by the names
its arguments carry. A client with `--presentation=none` loads no pack wording (the shared layer still
loads); `--no-wording` loads no layer at all and shows only fallbacks, and plays exactly the same
(`I-5`). A code no wording knows is therefore shown as the code itself.

## 8. The far field (required)

The 2D pack's `far_field/<world-key>.yaml` carries `boundary`, `water` and `surround`
([`MODULE_SPEC.md`](../../docs/MODULE_SPEC.md) §6.1.1; `docs/DECISIONS.md` `ARC-102`). The client draws the
surround past the land rectangle, never clamps the camera, and is checked to draw no clear-colour pixel at
any reachable extreme at the widest aspect the settings allow (`ARC-103`). `clear_color` remains in
`renderer/godot.yaml` but must never be visible.

**Which world.** The client takes `--world-key=<key>`, the World Pack directory name of the world it
presents; `mineworld-2d` passes the basename of its `--world` directory, and a `--server` join requires
`--world-key` (until the protocol carries a pack id, revisited with S21). Without a key it refuses with
`FAR_FIELD_WORLD_UNKNOWN`; a key the pack has no file for refuses with `FAR_FIELD_MISSING`. A refusal
prints `[mineworld-2d] FAR_FIELD_<CODE>: <detail>`, shows the same line on screen, does not enter the
world, and in a scripted or harness mode exits with status 3. There is no fallback far field.

**A world's chosen far field (`--far-field=<pack-dir>`, `ARC-376`).** A world the pack does not present
(the guide's Corner Shop, any world an author writes) gets its far field from a setting the author chose:
`mineworld far-field <world> --setting <s> --into <dir>` writes `<dir>/2D`, a minimal Presentation Pack
holding `far_field/<world-key>.yaml` (`MODULE_SPEC.md` §6.1.1, "Settings"). With `--far-field=<dir>/2D` the
client reads `far_field/<world-key>.yaml` from that pack **instead of** the presentation pack, by the same
loader and codes; a refusal names the file it read. Everything else (art, wording, daylight) still comes
from the presentation pack. `mineworld-2d` resolves a relative `--far-field` against the folder it was
started in, refuses a missing directory before Godot starts (`mineworld-2d: --far-field: no directory
<abs>`, exit 2), and passes the absolute path on; when it hosts a world it adds none. `--far-field` with
`--presentation=none` is refused as contradictory.

**The plain-drawing exemption.** `--presentation=none` (§6) is a diagnostic drawing with no Presentation
Pack and therefore no far field; it prints
`[mineworld-2d] plain drawing: no Presentation Pack, no far field (diagnostic mode)`.

**Drawing.** Beneath the land: the land rectangle grown by `surround.extent_m`, filled with the palette's
`grass_lo` (base `land`) or `water` (base `water`); each declared `water` body as the wedge of its sector
from the origin, clipped to `[shore_m, land edge + extent_m]`, filled with `water`; then eight bands of
haze from `haze.from_m` to `haze.to_m` beyond the land edge, each blended toward `haze.colour` by its share
of that distance. The palette gains `water`.
