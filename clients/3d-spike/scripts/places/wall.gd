## How thick a plainly drawn wall is: one value for every wall this client makes from a place's disclosure
## (`docs/decisions/ARC-52.md`; #1026). The invisible perimeter, the drawn wall, a door's opening and a drawn
## house read it here, so what is seen, what stops the body and what a doorway leaves open agree.
class_name PlaceWall
extends RefCounted

## Metres. 0.20: the perimeter the `bodies` pack itself uses (step-11 SD-B11); no world discloses another.
## A variable, so that a check can draw a world with another thickness; nothing on the play path sets it.
static var thickness := 0.20
