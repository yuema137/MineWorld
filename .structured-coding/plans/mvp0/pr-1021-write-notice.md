# Issue #1021 — a player writes a text notice in the 2D and 3D clients

**Status:** released by the coordinating maintainer session on 2026-12-28. This is a plan, not a frozen operator
design: it changes no contract, no ownership boundary and no frozen invariant. If the work turns out to need one
of these, it stops and goes back. It builds on the board part of issue #926 (`publishing_rows`).

## 1. The gap

The world offers `publish-notice` to a person who may publish on a topic. An outside agent, the price clerk and
the scheduled controller can take the offer; a human cannot. Neither client's `intents.gd` composes it, so both
menus list it as not supported.

## 2. What the player does

On the board (key N) every text topic I may publish on has the button "Post a notice". It asks for the text, then
for the number of minutes the notice stands. Enter sends. Esc closes the line and sends nothing.

A typed text is kept until the world accepts a notice with it. If the notice is refused, or the player presses Esc
at either question, pressing the button again opens the line with that text in it, to be edited. Pressing the button
while the line already asks for that text changes nothing. The text is kept in memory per topic and dropped when the client joins another world.

## 3. What is reused

| Part | Reused |
| --- | --- |
| text entry | `MineWorldLineInput` (`clients/shared/hud/line_input.gd`), asked twice. It gains one optional argument, the text it opens with |
| panels | `clients/2d/scripts/hud/board_panel.gd` and `SliceBoardPanel` |
| reader | `MineWorldTrade.publishing_rows`; its rows gain buttons |
| words of a refusal | each client's existing line for the result of a request, with the existing `reason.*` words |

New: `MineWorldNoticeForm` (`clients/shared/trade/notice_form.gd`), the two questions and the kept texts, once for
both clients. It sends nothing itself: the client gives it a callable of its own `intents.gd`.

## 4. The request

Only the two `intents.gd` name `publish-notice` and build the payload
`{ topic, body: { text }, valid_for }`. The target is the offer's, the topic is the one of the person's own `topics`
record, the text is what was typed, unchanged, and `valid_for` is the typed minutes times 60. A line that is not a
whole number, or that the request cannot carry (`valid_for` is a u32), is sent as 0, and the server refuses it by its
bound, as with `sleep`.

## 5. What the clients do not decide

The button is there when the offer is made and the record says `may_publish` for a topic of kind `text`. An offer
marked unavailable is worded with its reason and greyed, and is still sent when pressed. No client counts posts,
measures the text or compares the minutes with the bounds; the bounds of the record are only shown, in the second
question and as its two suggestions.

## 6. Not in this change (issue #1022)

- Topics of kind `prices`: the board says that this client cannot write that kind of notice yet.
- The limit of 280 bytes for a text is not in the `topics` record. The player learns it from the refusal. A new
  field is a contract question.

## 7. A 3D detail

The typed line can now close while the board stays open. `slice_main.gd` gave the interaction menu its keys back
only when the line was the last thing holding the game, and closing the board did not do it. The one input gate
gives them back when it opens.

## 8. The board scrolls (issue #1048, added in the review of #1042)

A board of about twelve notices is taller than the view, so the button could stand below its edge. Both boards draw
their lines in `MineWorldFittedScroll` (`clients/shared/hud/fitted_scroll.gd`): Godot's `ScrollContainer`, as tall
as its content until it reaches the bottom of the view. The publishing part stands above the notices.

## 9. Checks

| Check | Proves |
| --- | --- |
| `clients/shared/checks/trade_check.gd` | the button for a publisher of a text topic; none without the offer, without `may_publish` or on a `prices` topic; still there when the offer is unavailable; the form keeps a refused text and forgets an accepted one |
| `tools/cli/tests/client_trade.rs` (real server, 2D and 3D) | a publisher posts from the board and a subscribed reader sees it; too long, a time out of range and one too many each show the server's reason; after a refusal the line opens with the text; the visitor has no button; in 3D the menu opens again afterwards; a board taller than the view stays inside it, and each of its lines and buttons can be scrolled into sight |
| `client_rules`, `client_text` | no rule in a client, no action type outside `intents.gd`, words complete in both languages |

The `client_trade` test must fail with the client files of `main`.

## 10. The keyboard (review of 2026-12-29)

The review pressed real keys and found three faults that the steps of the harness, which put the text into the line
directly, could not see. All are repaired here; the second and third were on `main` for the talk line too, and one
repair serves both lines.

1. After Enter on the text, the line showed the second question but no longer took keys, in both clients: Godot's
   `LineEdit` stops editing when a text is submitted. The line now sets `keep_editing_on_text_submit`.
2. In 2D the first Esc only stopped the editing; the line stayed open and the next letters were game keys. The line
   now takes Esc itself, before the `LineEdit`.
3. In 2D the letters w, a, s and d walked the person while they were typed, because the walker reads the state of the
   keys, not the events. The walker now takes no walk keys while the line is open. A walk that was already asked for
   goes on. The settings menu stops the whole walker as before; the two are apart, so closing one frees only itself.

| Check | What it presses |
| --- | --- |
| `clients/shared/checks/typed_line_check.gd` | real keys in the line: both questions, one Esc, the kept text |
| the `keys` step in `a_publisher_writes_a_notice_from_the_2d_board` and `…_3d_board` | a whole notice on real keys in the whole client, each `d` held for a second: one request, 0 mm walked |
