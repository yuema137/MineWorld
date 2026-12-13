#!/bin/zsh
# Phase-1 analysis (research-plan-social-sim §8 phase 1): T1 network/partner measures, T2 scripted relays, T3 votes
# and responses. Writes results/phase1-*.tsv.
E=/Users/yuema137/mineworld-worktrees/_evidence/exp-social-2
PY="/opt/homebrew/bin/python3.12"
cd $E || exit 1
mkdir -p results
T1=(t1-mt-two-quarters-decay30-rule t1-mt-two-quarters-decay30-motivated t1-mt-two-quarters-decay30-decl0-rule
    t1-mt-two-quarters-decay30-decl0-motivated t1-mt-two-quarters-decay30-decl100-rule
    t1-mt-two-quarters-decay30-decl100-motivated t1-sc-rule t1-sc-motivated)
T2=(t2-news-hub-rule t2-news-hub-motivated t2-news-peripheral-rule t2-news-peripheral-motivated)
T3=(t3-ballot-rule-p300 t3-ballot-rule-p500 t3-ballot-rule-p700 t3-ballot-motivated-p300 t3-ballot-motivated-p500
    t3-ballot-motivated-p700 t3-advocate-rule-p500 t3-advocate-motivated-p500 t3-resp-on-rule t3-resp-off-rule
    t3-resp-on-motivated t3-resp-off-motivated)
$PY -I scripts/analyse.py runs $T1 $T2 > /dev/null
$PY -I scripts/compare.py summary runs $T1 > results/phase1-t1-summary.tsv
for a in $T1; do $PY -I scripts/compare.py within runs $a clustering_friendly clustering_copresence_null; done > results/phase1-t1-closure.tsv
$PY -I scripts/compare.py summary runs $T2 > results/phase1-t2-summary.tsv
$PY -I scripts/diff_r.py runs $T2 > results/phase1-t2-relay.tsv
$PY -I scripts/t3_analyse.py runs $T3 > results/phase1-t3.tsv
