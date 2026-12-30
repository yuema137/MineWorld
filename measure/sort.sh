mkdir -p res
one() {
  S="$RUNNER_TEMP/save-$1"
  /usr/bin/time -f "SECONDS %e" target/release/mineworld run worlds/market-town --headless --seed "$1" --days 30 --save "$S" > /dev/null 2> "res/$1.err"
  python3 measure/sort5.py "$S" "$1" drawn > "res/$1.json"
  grep "^SUM" "res/$1.json"
  grep "^PLANNED" "res/$1.err" | sort | uniq -c | sed "s/^/WHY $1 /"
  echo "PLANS $1 $(grep -c '^PLANNED' "res/$1.err") WAITSOUT $(grep -c '^WAITSOUT' "res/$1.err") $(grep '^SECONDS' "res/$1.err")"
  rm -r "$S"
}
export -f one
for s in ${SEEDS:-1 7 42 2 3 4 5 6}; do echo "$s"; done | xargs -P 4 -L 1 bash -c 'one $0' 2>&1
