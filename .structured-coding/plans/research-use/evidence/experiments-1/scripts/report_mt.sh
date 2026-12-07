#!/bin/sh
# Analyse the Market Town arms and write the pre-registered comparisons to results/mt-*.txt.
E=/Users/yuema137/mineworld-worktrees/_evidence/exp-social-1
PY="/opt/homebrew/bin/python3.12 -I"
R=$E/runs
OUT=$E/results
mkdir -p "$OUT"
ARMS="mt-base mt-range1500 mt-range6000 mt-cafe-talkban mt-cafe-inviteban mt-spoke-private mt-remember-off mt-placebo-currency mt-shift-late mt-scarce mt-scarce6 mt-norel mt-rel-f5 mt-rel-f20 mt-rel-decl100 mt-nowake mt-motivated"
$PY "$E/scripts/analyse.py" "$R" $ARMS
$PY "$E/scripts/compare.py" summary "$R" $ARMS > "$OUT/mt-summary.tsv"
CORE="spoke greetings distinct_pairs rho_W_C rho_C_S rho_W_S gini_W rate_per_pair_hour friendly_ties isolates clustering_friendly clustering_copresence_null rho_F_R negative_regard_edges greet_reciprocity repeat_greet_share choice_pct_familiarity choice_pct_regard invited accept_rate activities"
{
  for a in mt-range1500 mt-range6000 mt-nowake mt-cafe-talkban mt-cafe-inviteban mt-spoke-private mt-remember-off mt-placebo-currency mt-shift-late mt-rel-f5 mt-rel-f20 mt-rel-decl100 mt-norel mt-motivated; do
    $PY "$E/scripts/compare.py" paired "$R" mt-base "$a" $CORE spoke_cafe spoke_park spoke_store spoke_workplace spoke_apartments spoke_station names_depth0 names_depth1 names_depth2 names_depth3
    echo
  done
} > "$OUT/mt-paired.tsv"
$PY "$E/scripts/compare.py" placebo "$R" mt-base mt-placebo-currency > "$OUT/mt-placebo.txt"
$PY "$E/scripts/compare.py" placebo "$R" mt-base mt-spoke-private >> "$OUT/mt-placebo.txt"
$PY "$E/scripts/compare.py" shift "$R" mt-base mt-shift-late dev,grace,hana > "$OUT/mt-shift.tsv"
for a in mt-scarce mt-scarce6; do $PY "$E/scripts/compare.py" food "$R" mt-base "$a" sandwich; echo; done > "$OUT/mt-food.tsv"
