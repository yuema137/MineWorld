#!/usr/bin/env bash
# A stand-in for Godot (GODOT=<this file>): prints the argument vector the launcher would give Godot, one
# argument per line, and exits 0. The resource-cache import pass (`--import`) prints nothing. An invite
# value is printed as given; the evidence only ever passes the literal placeholder T.
for a in "$@"; do
  [ "$a" = "--import" ] && exit 0
done
for a in "$@"; do
  printf '%s\n' "$a"
done
