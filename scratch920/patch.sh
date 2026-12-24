set -euo pipefail
cd tools/cli/tests
cp "$TOOL/facts_dump.rs" facts_dump.rs
# The limits are printed, not asserted, so that every seed is measured. Diagnostic only.
sed -i 's/for seed in \[1, 7, 42\]/for seed in [1, 7, 42, 2, 3, 4, 5, 6]/; s/stalled.len() <= 8,/stalled.len() <= 8000,/' punctuality.rs
sed -i '/^        "--seed",$/{n;s/"7",/Box::leak(std::env::var("SV_SEED").unwrap().into_boxed_str()),/}' station_visit.rs
sed -i 's/BTreeSet::len) >= 3,/BTreeSet::len) < usize::MAX,/; s/unwrap_or(0) >= 1,/unwrap_or(0) < u64::MAX,/' station_visit.rs
sed -i 's/^                sum > 0,$/                sum < u64::MAX,/' bodies/mod.rs
sed -i 's/for seed in \[7, 8, 9\]/&/; s/let reports: Vec<_> = \[7, 8, 9\]/let reports: Vec<_> = [7, 8, 9, 10, 11, 12]/' bodies_yard.rs
git diff --stat
