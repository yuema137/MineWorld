#!/bin/sh
# FR-1 Gate extraction (pr-fr-worded-facts.md §9.3), committed before the run. Measured, not pass/fail.
# Usage: mentions.sh CALLS_JSONL [SPEAKER_NAME]
#   M-a  LM `say` utterances (the `words` of every completed decision), and how many match RULE
#   M-b  with SPEAKER_NAME (e.g. "Bob Achterberg"): the same, for consults whose prompt is that person's
# RULE = \b(fines?|fined|lateness|deduct\w*|docked|penalt\w*|provision\w*|ballot\w*|vot(e|ed|es|ing))\b,
# case-insensitive. Bare "late" is excluded (E-6: everyday use).
set -eu
CALLS=$1
WHO=${2:-}
RULE='\b(fines?|fined|lateness|deduct[a-z]*|docked|penalt[a-z]*|provision[a-z]*|ballot[a-z]*|vot(e|ed|es|ing))\b'
words() {
  if [ -n "$WHO" ]; then
    jq -r --arg who "You are $WHO." 'select((.request.messages[0].text // "") | startswith($who)) | .completion.text | fromjson? | select(.act == "say") | .words // empty' "$CALLS"
  else
    jq -r 'select(.completion != null) | .completion.text | fromjson? | select(.act == "say") | .words // empty' "$CALLS"
  fi
}
total=$(words | grep -c . || true)
matched=$(words | grep -Eic "$RULE" || true)
printf 'utterances\t%s\nrule_mentions\t%s\n' "$total" "$matched"
