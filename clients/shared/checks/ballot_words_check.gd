extends SceneTree

## The entries about a ballot say what is chosen, in both languages, headless:
##
##   godot --headless --path clients/shared --script res://checks/ballot_words_check.gd

var _fails := 0


func _init() -> void:
	MineWorldText.load_layers("")
	var records := {
		"provisions": [
			{"provision": "late-fines", "title": "Fines for being late", "in_force": false},
			{"provision": "quiet-hours", "in_force": true}],
		"ballots": [
			{"ballot": 1, "provision": "late-fines", "change": "enact", "closes_at": 100, "voted": false},
			{"ballot": 2, "provision": "quiet-hours", "change": "repeal", "closes_at": 100, "voted": false}]}
	var seen := func(component: String) -> Variant: return records.get(component)
	var none := func(_component: String) -> Variant: return null
	for row: Array in [
		[seen, {"ballot": 1, "choice": "yes"}, "Vote yes: \"Fines for being late\" should come into force", "投赞成票：“Fines for being late”应当生效"],
		[seen, {"ballot": 1, "choice": "no"}, "Vote no: \"Fines for being late\" should not come into force", "投反对票：“Fines for being late”不应生效"],
		[seen, {"ballot": 2, "choice": "yes"}, "Vote yes: \"quiet hours\" should be repealed", "投赞成票：“quiet hours”应当废除"],
		[seen, {"ballot": 2, "choice": "no"}, "Vote no: \"quiet hours\" should stay in force", "投反对票：“quiet hours”应当保留"],
		[seen, {"provision": "late-fines", "change": "enact"}, "Propose a vote: \"Fines for being late\" should come into force", "提议表决：“Fines for being late”应当生效"],
		[seen, {"provision": "quiet-hours", "change": "repeal"}, "Propose a vote: \"quiet hours\" should be repealed", "提议表决：“quiet hours”应当废除"],
		# A ballot the world tells me nothing about: the choice, and no more.
		[none, {"ballot": 3, "choice": "no"}, "Vote no", "投反对票"],
		# An offer about something else, and one the player still has to fill in.
		[seen, {"item": {"entity": "4", "entity_type": "item"}}, "", ""],
		[seen, null, "", ""],
	]:
		var offered: Variant = row[1]
		var key := "action.propose" if offered is Dictionary and offered.has("change") else "action.vote"
		var act := key.trim_prefix("action.")
		for language: Array in [["en", row[2]], ["zh_Hans", row[3]]]:
			MineWorldText.set_language(language[0])
			var said := MineWorldBallotWords.label({"action_type": act, "payload": offered}, row[0])
			if said != language[1]:
				_fails += 1
				print("[FAIL] %s in %s reads '%s', not '%s'" % [offered, language[0], said, language[1]])
	print("ballot_words_check: %s" % ("PASS" if _fails == 0 else "FAIL"))
	quit(0 if _fails == 0 else 1)
