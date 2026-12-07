# `clients/protocol/evidence`

What the real Godot 4.7.2 engine produced, running `demo/` against a real
`mineworld server worlds/social-cafe --agent alice`. Regenerate with `../run.sh evidence` and
`../run.sh`.

```text
request-2d.json            the frames the 2D flavour submitted, as they went out: one `walk-to` the
                           point beside Alice at the counter, the `walk-step`s it paced while the
                           server walked it there round the café's furniture (`ARC-75`), then the
                           `talk`
request-3d.json            the frames the 3D flavour submitted — the same seat, the same walk, the
                           same words, and a reported position on the `talk`, which is the only
                           difference AC-13 permits
transcript-2d.log          the run that produced the first, on a fresh world
transcript-3d.log          the run that produced the second, on another fresh world
transcript-3d-wanderer.log a third run, on the OTHER seat of the second world: Alice tells it what the
                           first client said, which is AC-15 seen from inside a real client
server.log                 the two servers those runs were made against, in that order
simultaneous-2d.log        two Godot clients at once against one server, with the agent: three
simultaneous-3d.log        participants, one world instance in both, and Alice telling one of them
server-simultaneous.log    what the other had said
demo-scene.png             the windowed scene
transcript-window.log      the run that produced it
server-window.log          the server it was made against
affordances-market-town.log  `../run.sh affordances`: the module's live check (`checks/affordances_check.gd`)
                           against `worlds/market-town`, seated as `visitor` — every complete
                           affordance offered, a `buy` submitted unchanged and accepted, an
                           unavailable `give` sent and answered `too_far_away`, an incomplete `talk`
                           not sent, the revision rising
server-affordances.log     the server it was made against (saved to a scratch directory, since removed)
reconnect-market-town.log  `../run.sh reconnect`: the module's opt-in reconnect
                           (`checks/reconnect_check.gd`) against `worlds/market-town --town --hold 10`
                           — seated as `visitor` from the town, socket dropped without `leave`,
                           welcomed again `held` as the same Person. No resume secret is printed
server-reconnect.log       the server it was made against
admin-social-cafe.log      `../run.sh admin`: the `clock` frame after the welcome, the host's pause
                           (announced, a submit refused `paused`), resume, and a kick (`closing`
                           "kicked") — `checks/admin_check.gd`. The admin token is generated per run,
                           passed through the environment, and in no file here
server-admin.log           the server it was made against
rev2/rev2-market-town.log  `../run.sh rev2`: revision 2 from the far side in one run
                           (`checks/rev2_check.gd`, step-12 CP-E2) against `worlds/market-town --town
                           --agent alice --hold 10` — joined with invite and nickname, a `spoke` it did
                           not cause received, 60 s of deltas with the reconstruction equal to the
                           keyframe at three host pauses, dropped and resumed `held`, kicked
rev2/server.log            the server it was made against
request-2d-sit.json        AC-S34-8 (step 34, S34-f §5.8): the frames the 2D client sent when it clicked
                           `window-stools.1` in Social Café as seat `visitor` -- a `walk-to` the point, the
                           `walk-step`s it paced, then the `sit` (S34-e's shared chain on `too_far_away`)
request-3d-sit.json        the frame the 3D client sent when it walked up to the same seat, looked at it and
                           pressed E, on another fresh Social Café: the `sit`, with its reported position
transcript-2d-sit.log      both clients' printed lines from those runs (the checkout's path written `<repo>`).
transcript-3d-sit.log      Regenerate with `S34F_RECORD_EVIDENCE=clients/protocol/evidence cargo test -p
                           mineworld-cli --test client_3d_sit_player -- --ignored --exact
                           both_clients_ask_for_the_same_seat` (absolute path for the variable)
```

Each AC-13 flavour runs against a world of its own because a client walks from where the world seated
it, in steps the server plans and accepts one at a time (`ADOPTION.md` §4.2, `ARC-75`): frames
recorded on a world another run had already walked in could not be replayed against a fresh one.

`tools/cli/tests/ac13_semantic_parity.rs` reads the `request-*.json` files and compares each pair with
the server's own definition of a semantic core. They are frozen evidence: a change to them is a claim
that a client now sends something else, and it belongs with the run that produced it.
