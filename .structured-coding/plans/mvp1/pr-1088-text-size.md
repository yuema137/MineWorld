# PR plan: text stays readable in a small window, and a player chooses its size

## DESIGN FROZEN (operator approved 2026-12-29, item 44)

- **Approval, in the operator's words:** "全部同意" (all agreed), and on the progress page that holds item 44:
  "方向基本都同意，但是要注意generic 不要hardcode" (I agree with the direction of basically all of it, but mind that it is
  generic, do not hardcode).
- **What was approved:** text keeps a readable size when the window gets smaller, at least about 12 pixels, and the settings get a "text
  size". The price named with it: panels take more of a small picture, and long menus scroll more.
- **What follows from the second sentence:** the 12 is a named default with its source; no panel gets a size of its own for a small window.
- **Earlier decisions it changes:** the 3D client's stretch mode, `viewport` (`project.godot`, `clients/runtime`; `pr-s23-rt-shared-runtime.md`), becomes
  `canvas_items`, as in 2D; `SETTINGS.md` §§3 and 5 get one more setting. `ARC-76` and its split of settings from world rules are kept.

**Lifecycle:** `DESIGN FROZEN`, revision 2 (2026-12-29). Nothing is implemented. The red team read revision 1 and found four gaps: larger text also
enlarged the 2D town, slowed the mouse in 3D, did nothing in small windows, and the frame-time tool would have measured another picture. All four are worked in.

**Issue:** #1088, second part; the first part (long menus) is done. **Owner:** `clients/shared/settings` (`display.gd`).

## The problem

The 3D client draws a picture of 1600 × 900 and scales it to the window. Letters of 15 pixels are 12 in a window of 1280 × 720 and 7 in one 720 pixels
wide. The 2D client draws sharp letters in any window, but they shrink in the same way. Neither has a setting for larger text.

## The rule

Everything that is text or panel is drawn larger by one factor, the same for the whole window:

```text
stretch    how much the window scales the base view: min(width / base width, height / base height)
needed     least_text_px / (smallest_text_px × stretch), never below 1
factor     needed × the player's text size, never above the one that leaves the least view
```

- `factor` is Godot's `Window.content_scale_factor`. Panels already place themselves by the size of the view (`get_visible_rect`), wrap at a width and
  scroll, so a larger factor is for them a smaller view.
- **What a player sees:** below 1600 × 900 the letters stop shrinking. A menu line has 15 pixels at 1280 × 720, as in the large window. At and above that size
  nothing changes until somebody chooses a larger text.
- **Every step of the setting makes letters larger,** also in a small window, until the least view is reached: at 1280 × 720 that is exactly 200 %. Where a step
  has no further effect because of that limit, the menu says so beside the setting.
- It is computed when the window changes size and when the setting is applied. It is presentation only: nothing of it reaches the server.

| Named value | Default | Bounds | Source |
| --- | --- | --- | --- |
| `least_text_px`, set by the client's composition | 12 pixels of the window | 8 to 24 | Microsoft, [Typography in Windows](https://learn.microsoft.com/en-us/windows/apps/design/signature-experiences/typography): 12 px regular; smaller text is "illegible in some languages" |
| `smallest_text_px`, set by the client's composition | 12 pixels of the base view | 8 to 24 | the smallest letters both clients use, once the 11 of the typed line's hint is 12. A check holds that no label is smaller |
| `text_size`, the player's setting | 100 % | 100, 125, 150, 175, 200 % | [Xbox Accessibility Guideline 101](https://learn.microsoft.com/en-us/xbox/accessibility/xbox-accessibility-guidelines/101): players can enlarge text up to 200 % |
| the base view | each client's own `viewport_width` and `viewport_height`, 1600 × 900 today | | read from the window's `content_scale_size`, not from the project file, because tools set another |
| the least view | `MineWorldSettings.MIN_WINDOW`, 640 × 360 | | the smallest window the settings allow |

**Named, not promised:** the same guideline asks for 18 pixels at 1080p by default. A menu line has 18 there (15 × 1.2), the smallest letters 14. Changing the default
sizes is another question. On a screen with double density 12 pixels are half as tall as elsewhere; the approval speaks of pixels, and the setting helps there. Whether
the least size should follow the density goes to the operator with pictures.

## What must not change with the factor

- **The 2D town.** It is drawn in the same window as the panels, so the factor would enlarge streets and people too: at 200 % only a quarter of the town
  would be in view. The camera's zoom is divided by the factor, so the same part of the town stays in view. Text in the town (names, speech, markers, names of places)
  follows the factor, and nothing else in it does.
- **Looking around in 3D.** `player.gd` turns the camera by the mouse's way in units of the view, which shrink with the factor: at 200 % the camera would turn half as
  fast. The way is multiplied by the factor, which keeps today's feel in every window.

## The 3D picture keeps its cost

With `viewport` a larger factor would also make the 3D picture coarser: at 200 % it would be drawn with 800 × 450 pixels. So the 3D client changes to `canvas_items`: letters and
panels are drawn in the pixels of the window, and the 3D picture gets its own scale.

- `scaling_3d_scale` = the player's render scale × the launch factor (`ARC-291`) × min(1, 1 / stretch). So the 3D picture never has more pixels than today:
  the base view at most, and fewer in a smaller window.
- At 1600 × 900 and 100 % the result is today's picture, pixel for pixel. That is a test.
- **What gets a little rougher:** in a window below 1600 × 900 the 3D picture is drawn at the window's size, no longer larger and then scaled down. That scaling smoothed edges;
  only FXAA is left there (`msaa_3d` is off). Pictures of the town at 1280 × 720, before and after, go on the progress page.
- Names over people and price boards (`Label3D`) are sized by a share of the picture's height. The names follow `factor`, the boards do not: they are things in the
  world.

| Way | Verdict |
| --- | --- |
| **One factor for the window, 3D scaled apart** | **chosen:** no panel changes, both clients share it |
| Factor alone, stretch stays `viewport` | no: larger text would make the world blurry |
| A theme with larger fonts | no: sizes are set at some twenty places, and gaps, bars and widths would not follow |
| Panels in a viewport of their own | no: input, focus and stacking would have to be passed on; nothing is gained over the factor |
| A larger smallest window | no: it takes away what people can do today |

## Tests

| Test | Fault it must catch |
| --- | --- |
| 3D and 2D at 1600 × 900, 1280 × 720, 960 × 540, 720 × 405, 640 × 360: every visible label has letters of at least 12 pixels in the window, every panel lies in the view, the last entry of a menu of 40 can be reached by key | the factor left out; a panel cut off |
| the same sizes at 200 % | the least view not kept |
| at 1280 × 720 every step from 100 to 200 % makes the letters larger; at 720 × 405 the menu names the limit | a setting without effect |
| 2D: the same part of the town is in view at 100 and at 200 %, and names in it are larger | a zoomed town |
| 3D: the same way of the mouse gives the same turn at 100 and at 200 % | a slower camera |
| 1600 × 900 at 100 %: the 3D still is the same as before, pixel for pixel, on the same machine | another 3D resolution or filter |
| 2560 × 1440: the 3D picture has no more pixels than today | the scale of the 3D picture left out |
| the setting is saved, read, refused outside its values; Revert brings the old size back | as for the other settings |
| a window resized while a menu is open: focus stays on its entry | a rebuild of the panels |
| in both languages | Chinese lines that no longer wrap |
| **nothing hardcoded:** the shared check project with a base view of 1000 × 800, smallest text 10 and least text 14: the factor follows from these | 1600, 900 or 12 in the code |
| `slice_perf.gd` with `--res=1920x1080`: the 3D picture has 1920 × 1080 pixels and is recorded so | the base view read from the project |
| frame time of the 3D town before and after at 1600 × 900 and 1280 × 720 | a picture that costs more |

**The frame-time tool changes first,** because "a frame takes longer" is a reason to stop. `slice_perf.gd` records the size of the picture it really got and the 3D scale, not `get_texture().get_size()`, which
is wrong with `canvas_items`. It refuses to measure when the screen gave it a smaller window than asked.

**Checks and tools that meet the new size:** `hud_panels_check.gd`, `hud_words_check.gd` and `connection_end_check.gd` set `content_scale_size` themselves. The picture is read back
in `shots.gd`, the `slice_probe*.gd` family, `walk_clip.gd`, `sit_frames.gd` and `prop_shots.gd`; they now get it in the size of the window. Each one that expects 1600 × 900 is changed on purpose and named in the PR.

## Execution contract

- **Base:** `main`, a fresh branch. The base commit is recorded here at the first commit. No save and no server is touched.
- **Paths:** `clients/shared/settings` with its menu, words in both languages and checks; `clients/shared/SETTINGS.md`; the stretch mode in `clients/3d-spike/project.godot` and `clients/runtime`;
  `clients/3d-spike/scripts` for names over people, `player.gd`, `slice_perf.gd` and the tools named above; `clients/2d/scripts` for the camera and the text in the town; `line_input.gd` (11 to 12); one check in each client.
- **Commits:** (1) the factor as a pure function, with its tests; (2) the setting; (3) 2D uses it, camera and names included; (4) the frame-time tool, then 3D: stretch mode, 3D scale, names, mouse; (5) checks at all sizes, frame times, pictures. Each with
  its tests.
- **Accepted when** every test above passes, and pictures of the menu at 1280 × 720 and 720 × 405 and of the town at 1280 × 720, before and after, are on the progress page.
- **Stop and ask** when the 3D still at 1600 × 900 changes, when a frame takes longer than before, or when a panel does not fit into 640 × 360.
