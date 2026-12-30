set -uo pipefail
H=$PWD/.github/mt2; mkdir -p /tmp/pics/after /tmp/pics/before
run() { timeout 2400 godot --path "$1/clients/3d-spike" --script $H/pics.gd -- /tmp/pics/$2 2>&1 | grep -E "PIC|SCRIPT|Vulkan|Parse"; ls /tmp/pics/$2 | wc -l; }
run "$PWD" after
git fetch -q --depth 1 origin main; git checkout -q FETCH_HEAD -- clients presentation && echo "before: $(git rev-parse --short FETCH_HEAD)"
git diff --name-only --diff-filter=A FETCH_HEAD -- clients | xargs -r git rm -qf --; godot --headless --path clients/3d-spike --import > /dev/null 2>&1; run "$PWD" before
