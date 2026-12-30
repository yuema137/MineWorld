import subprocess
def sh(c,t=1800):
    p=subprocess.run(c,shell=True,capture_output=True,text=True,timeout=t); return p.returncode,p.stdout+p.stderr
sh("godot --headless --import --path clients/3d-spike")
for n in ("sit_jumps_check","seat_clips_check","seat_hang_check","seat_measure_check","seat_bodies_check","same_places_check","player_placed_check","seats_drawn_check","seat_way_check","stool_room_check","head_lag_check"):
    r,o=sh(f"timeout 900 godot --headless --path clients/3d-spike --fixed-fps 60 --script res://scripts/checks/{n}.gd"); print("##",n,r,"\n".join([l for l in o.splitlines() if "PASS" in l or "FAIL" in l or "SCRIPT" in l][-4:])[:900],flush=True)
r,o=sh("cd clients/2d && godot --headless --import --path . >/dev/null 2>&1; timeout 900 godot --headless --path . --script ../shared/checks/sit_pose_check.gd"); print("## sit_pose_check",r,[l for l in o.splitlines() if "PASS" in l or "FAIL" in l],flush=True)
