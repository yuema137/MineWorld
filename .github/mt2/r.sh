#!/usr/bin/env bash
set -uo pipefail
export CARGO_INCREMENTAL=0 CARGO_PROFILE_DEV_DEBUG=0
H=$PWD/.github/mt2
v() { echo "== validate $1"; target/debug/mineworld packs validate "$1" 2>&1 | tail -8; echo "== ended ${PIPESTATUS[0]}"; }
find presentation -maxdepth 3 -name manifest.yaml
cargo build --locked -q -p mineworld-cli --bin mineworld || { echo "== build FAIL"; exit 1; }
for d in presentation/mineworld-default/3D presentation/mineworld-greybox/3D; do v $d; done
for d in mineworld-default mineworld-greybox; do f=presentation/$d/3D/places/shells.yaml; cp $f /tmp/keep
echo "== planted: $d, a room 90 m high"; python3 - "$f" <<'P'
import sys,re
p=sys.argv[1]; t=open(p).read(); n,k=re.subn(r'"height_m": 3\.\d','"height_m": 90.0',t,count=1); assert k==1; open(p,"w").write(n)
P
v presentation/$d/3D; cp /tmp/keep $f
echo "== planted: $d, a ceiling of a material the pack has not"; python3 - "$f" <<'P'
import sys,re
p=sys.argv[1]; t=open(p).read(); n,k=re.subn(r'"ceiling": \{ ?"material": "\w+"','"ceiling": { "material": "no_such"',t,count=1); assert k==1; open(p,"w").write(n)
P
v presentation/$d/3D; cp /tmp/keep $f; done
cargo test --locked -p mineworld-cli --test packs 2>&1 | grep -E "^test |^error|panicked" | head -40
