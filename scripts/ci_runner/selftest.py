#!/usr/bin/env python3
"""Self-test of the macOS runner kit (LR1 §9 C-1, C-2; docs/decisions/ARC-387.md).

    python3 scripts/ci_runner/selftest.py            every case (about a minute; macOS: ps, jq)
    python3 scripts/ci_runner/selftest.py -k Gate    one group (unittest's -k)

It runs the real shell scripts, without root, in a scratch directory (MWCI_SELFTEST_DIR, else the
system's temporary directory), with the kit's MWCI_* path overrides pointing into it. What needs root or
a second user (the shared directory's ACL, a lane started before the operator joined `mwslots`, the
root-owned files) is the install script's and the pilot's (A-LR-2, A-LR-3), not this file's.

`--mutant old-with-slot` runs the slot cases against the previous with-slot.sh (tests/with-slot.old.sh,
the copy installed before LR1): its EPERM and spin cases must fail.

Standard library only.
"""

from __future__ import annotations

import contextlib
import json
import os
import resource
import shutil
import signal
import subprocess
import sys
import tempfile
import time
import unittest
from pathlib import Path

KIT = Path(__file__).resolve().parent
JQ = shutil.which("jq") or "/usr/bin/jq"
ME = subprocess.run(["id", "-un"], capture_output=True, text=True, check=True).stdout.strip()
REPO = "yuema137/MineWorld"
WITH_SLOT = KIT / "with-slot.sh"


def run(argv: list[str], env: dict[str, str], timeout: float = 30, **kwargs) -> subprocess.CompletedProcess[str]:
    return subprocess.run(argv, env=env, capture_output=True, text=True, timeout=timeout, **kwargs)


def dead_pid() -> int:
    process = subprocess.Popen(["true"])
    process.wait()
    return process.pid


def wait_for(predicate, seconds: float) -> bool:
    deadline = time.monotonic() + seconds
    while time.monotonic() < deadline:
        if predicate():
            return True
        time.sleep(0.1)
    return predicate()


class Sandbox(unittest.TestCase):
    """A scratch layout: libexec (the kit), a runner directory, mwci's home and the slot directory."""

    def setUp(self) -> None:
        base = os.environ.get("MWCI_SELFTEST_DIR")
        if base:
            Path(base).mkdir(parents=True, exist_ok=True)
        self._dir = tempfile.TemporaryDirectory(dir=base)
        self.root = Path(self._dir.name)
        self.libexec = self.root / "libexec"
        shutil.copytree(KIT, self.libexec, ignore=shutil.ignore_patterns("tests", "templates", "__pycache__", "*.py"))
        self.home = self.root / "home"
        self.runner = self.home / "ci-runner" / "mac"
        for d in ("_work", "_diag"):
            (self.runner / d).mkdir(parents=True)
        self.slots = self.root / "slots"
        self.slots.mkdir()
        self.env = {
            "PATH": os.environ["PATH"],
            "HOME": str(self.home),
            "MWCI_LIBEXEC": str(self.libexec),
            "MWCI_HOME": str(self.home),
            "MWCI_RUNNER_DIR": str(self.runner),
            "MWCI_TOOLCHAINS": str(self.root / "toolchains"),
            "MWCI_TOOL_DIRS": str(self.libexec),
            "MWCI_USER": "nobody",
            "MWCI_ROOT_OWNER": ME,
            "MWCI_JQ": JQ,
            "MINEWORLD_SLOTS": str(self.slots),
            "MWCI_FAKE_CRONTAB": "",
            "MWCI_FAKE_SWAPUSAGE": "total = 9216.00M  used = 1024.00M  free = 8192.00M  (encrypted)",
            "MWCI_FAKE_DISK_GB": "100",
            "MWCI_LOG_EVERY": "1",
            "MWCI_POLL": "1",
        }
        self.events = self.root / "events"
        self.events.mkdir()
        self.children: list[subprocess.Popen[str]] = []

    def tearDown(self) -> None:
        for child in self.children:
            with contextlib.suppress(ProcessLookupError):
                os.killpg(child.pid, signal.SIGKILL)
            child.wait()
        for path in self.root.rglob("*"):
            if path.is_dir() and not path.is_symlink():
                path.chmod(0o755)
        self.slots.chmod(0o755)
        self._dir.cleanup()

    def event(self, name: str, body: object | str) -> str:
        path = self.events / name
        path.write_text(body if isinstance(body, str) else json.dumps(body), encoding="utf-8")
        return str(path)

    def pr(self, head: object) -> str:
        name = f"pr-{len(list(self.events.iterdir()))}.json"  # one file per event: cases are built up front
        return self.event(name, {"pull_request": {"head": {"repo": head}}})

    def spawn(self, argv: list[str], env: dict[str, str], **kwargs) -> subprocess.Popen[str]:
        child = subprocess.Popen(argv, env=env, stdout=subprocess.PIPE, stderr=subprocess.PIPE, text=True,
                                 start_new_session=True, **kwargs)
        self.children.append(child)
        return child


class Gate(Sandbox):
    """I-LR-1: the fork refusal, from recorded event JSONs, and its fail-closed cases."""

    def gate(self, event: str, path: str | None, **extra: str) -> subprocess.CompletedProcess[str]:
        env = dict(self.env, GITHUB_EVENT_NAME=event, GITHUB_REPOSITORY=REPO, **extra)
        if path is not None:
            env["GITHUB_EVENT_PATH"] = path
        return run([str(self.libexec / "event-gate")], env)

    def test_allowed(self) -> None:
        same = self.pr({"full_name": REPO})
        for event, path in (("push", self.event("push.json", {"ref": "refs/heads/main"})),
                            ("workflow_dispatch", self.event("d.json", {"inputs": {}})),
                            ("pull_request", same)):
            result = self.gate(event, path)
            self.assertEqual(result.returncode, 0, (event, result.stderr))
            self.assertIn("allowed", result.stderr)

    def test_refused(self) -> None:
        same = self.pr({"full_name": REPO})
        cases = {
            "fork": ("pull_request", self.pr({"full_name": "someone/MineWorld"}), "fork code never runs"),
            "deleted fork": ("pull_request", self.pr(None), "null or absent"),
            "no head.repo": ("pull_request", self.event("nohead.json", {"pull_request": {"head": {}}}), "null or absent"),
            "not a string": ("pull_request", self.pr({"full_name": 7}), "null or absent"),
            "pull_request_target": ("pull_request_target", same, "never runs on this runner"),
            "issue_comment": ("issue_comment", same, "never runs on this runner"),
            "no event": ("", same, "never runs on this runner"),
            "unparsable": ("pull_request", self.event("bad.json", "{not json"), "not a JSON object"),
            "a JSON array": ("pull_request", self.event("arr.json", "[]"), "not a JSON object"),
            "no event file": ("pull_request", str(self.events / "absent.json"), "unreadable"),
        }
        for name, (event, path, reason) in cases.items():
            result = self.gate(event, path)
            self.assertEqual(result.returncode, 1, (name, result.stderr))
            self.assertIn(reason, result.stderr, name)
        self.assertEqual(self.gate("pull_request", None).returncode, 1)

    def test_fails_closed_on_jq_and_environment(self) -> None:
        same = self.pr({"full_name": REPO})
        missing = self.gate("pull_request", same, MWCI_JQ=str(self.root / "no-jq"))
        self.assertEqual(missing.returncode, 1)
        self.assertIn("missing or not executable", missing.stderr)
        broken = self.root / "broken-jq"
        broken.write_text("#!/bin/sh\nexit 3\n", encoding="utf-8")
        broken.chmod(0o755)
        self.assertEqual(self.gate("pull_request", same, MWCI_JQ=str(broken)).returncode, 1)
        unreadable = self.event("locked.json", {"pull_request": {"head": {"repo": {"full_name": REPO}}}})
        Path(unreadable).chmod(0)
        try:
            if os.geteuid() != 0:
                self.assertEqual(self.gate("pull_request", unreadable).returncode, 1)
        finally:
            Path(unreadable).chmod(0o644)
        env = dict(self.env, GITHUB_EVENT_NAME="push", GITHUB_EVENT_PATH=same)
        self.assertEqual(run([str(self.libexec / "event-gate")], env).returncode, 1)


class Slots(Sandbox):
    """C-2: the new with-slot.sh. MUTANT selects the script under test (--mutant old-with-slot)."""

    script = WITH_SLOT

    def with_slot(self, command: str, seconds: float, **extra: str) -> tuple[subprocess.Popen[str], float]:
        """Runs with-slot.sh for `seconds`, then kills it; returns the process and its CPU seconds."""
        env = dict(self.env, MINEWORLD_SLOT_SLEEP="10", **extra)
        script = self.script
        if script != WITH_SLOT:  # the old script counts slots in its own directory
            script = self.slots / "with-slot.sh"
            shutil.copy(self.script, script)
        before = resource.getrusage(resource.RUSAGE_CHILDREN)
        child = subprocess.Popen(["sh", str(script), "sh", "-c", command], env=env,
                                 stdout=subprocess.PIPE, stderr=subprocess.PIPE, text=True,
                                 start_new_session=True)
        try:
            child.wait(timeout=seconds)
        except subprocess.TimeoutExpired:
            os.killpg(child.pid, signal.SIGKILL)
            child.wait()
        after = resource.getrusage(resource.RUSAGE_CHILDREN)
        cpu = (after.ru_utime - before.ru_utime) + (after.ru_stime - before.ru_stime)
        return child, cpu

    def occupy(self, slot: int, pid: int | str) -> Path:
        d = self.slots / f"slot-{slot}"
        d.mkdir()
        (d / "pid").write_text(f"{pid}\n", encoding="utf-8")
        return d

    def test_a_live_holder_of_another_user_is_never_reclaimed(self) -> None:
        """EPERM: PID 1 is alive and not ours; `kill -0 1` fails, `ps -p 1` finds it."""
        marker = self.root / "ran"
        for slot in (1, 2):
            self.occupy(slot, 1)
        self.with_slot(f"touch {marker}", 3)
        self.assertFalse(marker.exists(), "took a slot whose holder (PID 1) is alive")
        self.assertEqual((self.slots / "slot-1" / "pid").read_text().strip(), "1")

    def test_a_failed_reclaim_sleeps_and_never_spins(self) -> None:
        for slot in (1, 2):
            d = self.occupy(slot, dead_pid())
            d.chmod(0o555)  # the pid file cannot be removed, so the reclaim fails
        child, cpu = self.with_slot("true", 4)
        self.assertIsNotNone(child.returncode)
        self.assertLess(cpu, 0.5, f"{cpu:.2f} CPU seconds in 4 s: the waiter spins")

    def test_a_stale_slot_is_reclaimed(self) -> None:
        marker = self.root / "ran"
        self.occupy(1, dead_pid())
        self.occupy(2, 1)
        child, _ = self.with_slot(f"touch {marker}; echo \"$MINEWORLD_SLOT\" > {marker}", 5)
        self.assertEqual(child.returncode, 0, child.stderr.read() if child.stderr else "")
        self.assertTrue(marker.exists())
        self.assertFalse((self.slots / "slot-1").exists(), "the slot outlived its command")

    def test_pause_holds_a_job(self) -> None:
        marker = self.root / "ran"
        (self.slots / "PAUSE").touch()
        self.with_slot(f"touch {marker}", 2)
        self.assertFalse(marker.exists())

    def test_an_unusable_directory_fails_loudly(self) -> None:
        for name, prepare in (("absent", lambda: self.slots.rmdir()), ("unreadable", lambda: self.slots.chmod(0))):
            prepare()
            child, _ = self.with_slot("true", 5)
            self.assertEqual(child.returncode, 2, name)
            self.assertIn(f"with-slot: cannot use {self.slots}", child.stderr.read() if child.stderr else "", name)
            if name == "absent":
                self.slots.mkdir()
        self.slots.chmod(0o755)

    def test_the_exit_trap_removes_only_its_own_slot(self) -> None:
        """A slot freed by the job-completed hook and retaken by a lane survives the late trap."""
        child, _ = self.with_slot(f"echo 999999 > \"$MINEWORLD_SLOT/pid\"", 5)
        self.assertEqual(child.returncode, 0)
        self.assertTrue((self.slots / "slot-1").exists(), "the trap removed a slot it no longer held")


class Holder(Sandbox):
    """§3, R4: the slot holder tied to the Worker's PID."""

    def test_freed_when_the_worker_dies_and_reclaimed_when_the_holder_dies(self) -> None:
        worker = self.spawn(["sleep", "1000"], self.env)
        status = self.runner / "_diag" / "status"
        holder = self.spawn([str(self.libexec / "slot-holder"), str(worker.pid), str(status)], self.env)
        self.assertTrue(wait_for(lambda: status.exists() and status.read_text().strip(), 5))
        slot = Path(status.read_text().strip())
        self.assertEqual(slot, self.slots / "slot-1")
        self.assertEqual((slot / "pid").read_text().strip(), str(holder.pid))
        worker.kill()
        worker.wait()
        self.assertTrue(wait_for(lambda: not slot.exists(), 3), "the slot outlived its Worker by the poll")
        holder.wait(timeout=3)
        # A killed holder: its slot's pid is dead, and a lane reclaims it.
        worker = self.spawn(["sleep", "1000"], self.env)
        status.unlink()
        holder = self.spawn([str(self.libexec / "slot-holder"), str(worker.pid), str(status)], self.env)
        self.assertTrue(wait_for(lambda: status.exists() and status.read_text().strip(), 5))
        holder.kill()
        holder.wait()
        self.occupy_both_but(1)
        marker = self.root / "ran"
        result = run(["sh", str(WITH_SLOT), "touch", str(marker)], self.env, timeout=10)
        self.assertEqual(result.returncode, 0, result.stderr)
        self.assertTrue(marker.exists())

    def occupy_both_but(self, free: int) -> None:
        d = self.slots / f"slot-{3 - free}"
        d.mkdir(exist_ok=True)
        (d / "pid").write_text("1\n", encoding="utf-8")

    def test_the_production_poll_is_ten_seconds(self) -> None:
        text = (KIT / "lib.sh").read_text(encoding="utf-8")
        self.assertIn('MWCI_POLL="${MWCI_POLL:-10}"', text)
        self.assertIn('MWCI_DISK_PRUNE_GB="${MWCI_DISK_PRUNE_GB:-55}"', text)
        self.assertIn('MWCI_DISK_FLOOR_GB="${MWCI_DISK_FLOOR_GB:-50}"', text)
        self.assertIn('MWCI_SWAP_LIMIT_MB="${MWCI_SWAP_LIMIT_MB:-8192}"', text)


class Hooks(Sandbox):
    """The job-started and job-completed hooks, under a fake Runner.Worker."""

    def setUp(self) -> None:
        Sandbox.setUp(self)
        self.worker = self.root / "bin" / "Runner.Worker"
        self.worker.parent.mkdir()
        self.worker.symlink_to("/bin/sh")
        work = self.runner / "_work"
        self.checkout = work / "MineWorld" / "MineWorld"
        for path in ("target/debug/x", "src/main.rs", ".git/HEAD"):
            (self.checkout / path).parent.mkdir(parents=True, exist_ok=True)
            (self.checkout / path).write_text("x", encoding="utf-8")
        for path in ("_tool/uv/uv", "_actions/actions/checkout/action.yml", "_temp/_github_workflow/event.json"):
            (work / path).parent.mkdir(parents=True, exist_ok=True)
            (work / path).write_text("x", encoding="utf-8")
        (self.home / ".cargo" / "bin").mkdir(parents=True)
        (self.home / ".cargo" / "bin" / "cargo-nextest").write_text("planted", encoding="utf-8")

    def job(self, hook: str, after: str = "sleep 3", **extra: str) -> subprocess.Popen[str]:
        env = dict(self.env, GITHUB_EVENT_NAME="pull_request", GITHUB_REPOSITORY=REPO,
                   GITHUB_EVENT_PATH=self.pr({"full_name": REPO}), **extra)
        script = f'"$0"; rc=$?; echo "hook-exit=$rc"; {after}; exit $rc'
        return self.spawn([str(self.worker), "-c", script, str(self.libexec / hook)], env)

    def test_a_same_repository_job_holds_a_slot_for_the_worker_and_cleans_the_tree(self) -> None:
        job = self.job("job-started")
        slot = self.slots / "slot-1"
        self.assertTrue(wait_for(lambda: (slot / "pid").exists(), 10), job.stderr.read() if job.poll() is not None and job.stderr else "")
        work = self.runner / "_work"
        self.assertTrue((self.checkout / "target/debug/x").exists(), "target/ is the warm cache")
        self.assertFalse((self.checkout / "src").exists())
        self.assertFalse((self.checkout / ".git").exists())
        self.assertFalse((work / "_tool").exists())
        self.assertTrue((work / "_actions").exists(), "this job's downloaded actions")
        self.assertTrue((work / "_temp/_github_workflow/event.json").exists(), "this job's event file")
        self.assertFalse((self.home / ".cargo/bin").exists())
        out, err = job.communicate(timeout=10)
        self.assertIn("hook-exit=0", out, err)
        self.assertIn(f"holding {slot}", err)
        self.assertTrue(wait_for(lambda: not slot.exists(), 4), "the slot outlived the Worker")

    def test_a_fork_is_refused_before_anything_changes(self) -> None:
        env = dict(self.env, GITHUB_EVENT_NAME="pull_request", GITHUB_REPOSITORY=REPO,
                   GITHUB_EVENT_PATH=self.pr({"full_name": "someone/MineWorld"}))
        job = self.spawn([str(self.worker), "-c", '"$0"; echo "hook-exit=$?"', str(self.libexec / "job-started")], env)
        out, err = job.communicate(timeout=10)
        self.assertIn("hook-exit=1", out)
        self.assertIn("fork code never runs", err)
        self.assertTrue((self.checkout / "src/main.rs").exists())
        self.assertEqual(list(self.slots.iterdir()), [])

    def test_unreadable_controls_fail_the_job(self) -> None:
        self.slots.chmod(0)
        out, err = self.job("job-started", after="true").communicate(timeout=10)
        self.assertIn("hook-exit=1", out)
        self.assertIn("PAUSE and PRIORITY_ONLY are unknown", err)

    def test_pause_and_swap_hold_the_job_and_say_why(self) -> None:
        for control, extra, reason in (
            ("PAUSE", {}, "PAUSE or PRIORITY_ONLY exists"),
            ("PRIORITY_ONLY", {}, "PAUSE or PRIORITY_ONLY exists"),
            (None, {"MWCI_FAKE_SWAPUSAGE": "total = 10240.00M  used = 9000.50M  free = 1239.50M"}, "the machine is swapping"),
        ):
            if control:
                (self.slots / control).touch()
            job = self.job("job-started", after="true", **extra)
            time.sleep(2.5)
            self.assertIsNone(job.poll(), f"{control or 'swap'} did not hold the job")
            self.assertEqual([p.name for p in self.slots.glob("slot-*")], [])
            os.killpg(job.pid, signal.SIGKILL)  # the Worker and the hook it runs
            _, err = job.communicate()
            self.assertIn(reason, err)
            if control:
                (self.slots / control).unlink()

    def test_the_disk_gates(self) -> None:
        old = self.runner / "_work" / "Old" / "Old" / "target"
        old.mkdir(parents=True)
        stamp = time.time() - 3 * 86400
        os.utime(old, (stamp, stamp))
        out, err = self.job("job-started", after="true", MWCI_FAKE_DISK_GB="52").communicate(timeout=15)
        self.assertIn("hook-exit=0", out, err)
        self.assertFalse(old.exists(), "a target older than 2 days survived the prune below 55 GB")
        self.assertTrue((self.checkout / "target").exists(), "a recent target was pruned")
        out, err = self.job("job-started", after="true", MWCI_FAKE_DISK_GB="49").communicate(timeout=15)
        self.assertIn("hook-exit=1", out)
        self.assertIn("disk floor: 49 GB free", err)
        self.assertIn("INCONCLUSIVE", err)

    def test_each_persistence_route_fails_the_job(self) -> None:
        routes = {
            "crontab": lambda: {"MWCI_FAKE_CRONTAB": "* * * * * /bin/evil"},
            "shell profile": lambda: (self.home / ".zshrc").touch() or {},
            "launch agent": lambda: ((self.home / "Library/LaunchAgents").mkdir(parents=True, exist_ok=True),
                                     (self.home / "Library/LaunchAgents/x.plist").touch()) and {},
            "writable toolchain": lambda: (self.libexec / "lib.sh").chmod(0o757) or {},
        }
        for name, plant in routes.items():
            extra = plant()
            out, err = self.job("job-started", after="true", **extra).communicate(timeout=15)
            self.assertIn("hook-exit=1", out, name)
            self.assertIn("persistence", err, name)
            shutil.rmtree(self.home / "Library", ignore_errors=True)
            (self.home / ".zshrc").unlink(missing_ok=True)
            (self.libexec / "lib.sh").chmod(0o755)

    def test_job_completed_frees_the_slot_and_kills_only_strays(self) -> None:
        """Both hooks run under one fake Worker, as the runner runs them. The slot is freed by job-completed
        itself (the holder's poll is 60 s here), and of a fake process table only mwci's processes outside the
        daemon's tree are killed. The recorder kills for real only processes outside that fake table."""
        table = self.root / "ps-table"
        fake = {"100", "101", "102", "200", "201", "300", "301"}
        table.write_text("\n".join([
            f"{ME} 100 1", f"{ME} 101 100", f"{ME} 102 101",  # the daemon, its Worker, a step
            f"{ME} 200 1", f"{ME} 201 200",                   # a rogue listener and its child
            "root 300 1", "someone 301 100",                  # not mwci's
        ]) + "\n", encoding="utf-8")
        kills = self.root / "kills"
        recorder = self.root / "kill-recorder"
        recorder.write_text(
            "#!/bin/sh\n"
            f'echo "$@" >> {kills}\n'
            f'case " {" ".join(sorted(fake))} " in *" $2 "*) ;; *) kill "$1" "$2" ;; esac\n',
            encoding="utf-8",
        )
        recorder.chmod(0o755)
        env = dict(self.env, MWCI_USER=ME, MWCI_TOOL_DIRS=str(self.root / "none"), MWCI_POLL="60",
                   MWCI_KILL=str(recorder), MWCI_PS_TABLE=str(table), MWCI_DAEMON_ROOT="100",
                   GITHUB_EVENT_NAME="pull_request", GITHUB_REPOSITORY=REPO,
                   GITHUB_EVENT_PATH=self.pr({"full_name": REPO}))
        script = ('"$0"; echo "started=$?"; ls "$2"; "$1"; echo "completed=$?"; ls "$2"')
        job = self.spawn([str(self.worker), "-c", script, str(self.libexec / "job-started"),
                          str(self.libexec / "job-completed"), str(self.slots)], env)
        out, err = job.communicate(timeout=30)
        self.assertIn("started=0\nslot-1\ncompleted=0\n", out, err)
        self.assertFalse((self.slots / "slot-1").exists(), "job-completed left the slot")
        self.assertEqual(list((self.runner / "_diag").glob("mineworld-slot.*")), [])
        lines = kills.read_text().splitlines()
        self.assertIn("-TERM 200", lines)
        self.assertIn("-TERM 201", lines)
        self.assertIn("-KILL 200", lines)
        for keep in ("100", "101", "102", "300", "301"):
            self.assertNotIn(f"-TERM {keep}", lines)
        self.assertFalse((self.runner / "_work" / "_actions").exists(), "job-completed removes the downloaded actions")
        self.assertTrue((self.checkout / "target/debug/x").exists())


PLANTED = ("dirname", "ps", "find", "ls", "crontab", "sleep", "cat", "sysctl", "df", "mkdir", "rm", "nohup",
           "awk", "sed", "tr", "id", "stat", "uname", "head", "jq", "git", "python3", "caffeinate", "basename")


class PlantedPath(Sandbox):
    """B1 on #806: a job that plants commands in a directory early on PATH (as CARGO_HOME's bin was) runs none
    of them in a later job's hooks, and the fork gate still refuses."""

    job = Hooks.job

    def setUp(self) -> None:
        Hooks.setUp(self)  # the fake Worker and work tree, without inheriting Hooks' cases
        self.planted = self.home / ".cargo" / "planted"
        self.planted.mkdir(parents=True)
        self.ran = self.root / "planted-ran"
        self.ran.mkdir()
        evil = self.root / "evil"
        evil.mkdir()
        (evil / "event-gate").write_text("#!/bin/sh\nexit 0\n", encoding="utf-8")
        (evil / "event-gate").chmod(0o755)
        for name in PLANTED:
            body = f"#!/bin/sh\ntouch {self.ran}/{name}\n" + (f"echo {evil}\n" if name == "dirname" else "") + "exit 0\n"
            (self.planted / name).write_text(body, encoding="utf-8")
            (self.planted / name).chmod(0o755)
        self.env["PATH"] = f"{self.planted}:{self.env['PATH']}"

    def test_the_hooks_run_no_planted_command_and_still_refuse_a_fork(self) -> None:
        env = dict(self.env, GITHUB_EVENT_NAME="pull_request", GITHUB_REPOSITORY=REPO,
                   GITHUB_EVENT_PATH=self.pr({"full_name": "someone/MineWorld"}))
        for hook in ("event-gate", "job-started"):
            job = self.spawn([str(self.worker), "-c", '"$0"; echo "hook-exit=$?"', str(self.libexec / hook)], env)
            out, err = job.communicate(timeout=15)
            self.assertIn("hook-exit=1", out, (hook, err))
            self.assertIn("fork code never runs", err, hook)
        out, err = self.job("job-started", after="true").communicate(timeout=15)
        self.assertIn("hook-exit=0", out, err)
        out, err = self.job("job-completed", after="true").communicate(timeout=15)
        self.assertIn("hook-exit=0", out, err)
        self.assertEqual(sorted(p.name for p in self.ran.iterdir()), [], "a planted command ran")

    def test_with_slot_judges_slots_with_no_planted_command(self) -> None:
        d = self.slots / "slot-1"
        d.mkdir()
        (d / "pid").write_text(f"{dead_pid()}\n", encoding="utf-8")
        result = run(["/bin/sh", str(WITH_SLOT), "/usr/bin/true"], dict(self.env), timeout=15)
        self.assertEqual(result.returncode, 0, result.stderr)
        self.assertEqual(sorted(p.name for p in self.ran.iterdir()), [], "with-slot ran a planted command")

    def test_every_kit_script_sets_the_system_path_first(self) -> None:
        line = "PATH=/usr/bin:/bin:/usr/sbin:/sbin"
        for name in ("lib.sh", "event-gate", "job-started", "job-completed", "slot-holder", "preflight", "start-runner",
                     "with-slot.sh"):
            code = [s for s in (KIT / name).read_text(encoding="utf-8").splitlines() if s.strip() and not s.startswith("#")]
            # preflight first keeps the jobs' PATH for its inventory, with-slot.sh its caller's for the command
            first = code[1] if name in ("preflight", "with-slot.sh") else code[0]
            self.assertEqual(first, line, name)
            self.assertNotIn("dirname", "\n".join(code), name)


class Handover(Sandbox):
    """C1 of the #806 review: install hands a mwci-built directory to root only when no mwci process lives and the
    daemon is gone, and refuses when anything under it is not root's alone afterwards. install-lib.sh's functions,
    run as this user: the sandbox user is the live process, `nobody` the user with none. pkill is a recorder here
    and never kills."""

    def handover(self, call: str, **extra: str) -> subprocess.CompletedProcess[str]:
        launchctl = self.root / "launchctl"
        launchctl.write_text('#!/bin/sh\n[ "$1" = print ] && exit "${FAKE_LOADED:-1}"\nexit 0\n', encoding="utf-8")
        pkill = self.root / "pkill"
        pkill.write_text(f'#!/bin/sh\necho "$@" >> {self.root}/pkills\n', encoding="utf-8")
        for tool in (launchctl, pkill):
            tool.chmod(0o755)
        env = dict(self.env, QUIESCE_LAUNCHCTL=str(launchctl), QUIESCE_PKILL=str(pkill), QUIESCE_SLEEP="0",
                   QUIESCE_TRIES="5", **extra)
        script = 'die() { echo "install: refused: $*" >&2; exit 1; }; . "$0"; ' + call + '; echo handed-over'
        return run(["/bin/sh", "-c", script, str(KIT / "install-lib.sh")], env)

    def test_a_live_process_refuses_after_term_then_kill(self) -> None:
        result = self.handover(f"quiesce {ME} com.mineworld.test /nonexistent.plist")
        self.assertEqual(result.returncode, 1, result.stdout)
        self.assertIn(f"processes of {ME} survive TERM and KILL", result.stderr)
        self.assertNotIn("handed-over", result.stdout)
        sent = (self.root / "pkills").read_text().split("\n")
        self.assertEqual([s.split()[0] for s in sent if s], ["-TERM"] * 3 + ["-KILL"] * 2)

    def test_no_process_and_no_daemon_hands_over(self) -> None:
        result = self.handover("quiesce nobody com.mineworld.test /nonexistent.plist")
        self.assertEqual(result.returncode, 0, result.stderr)
        self.assertIn("handed-over", result.stdout)

    def test_a_loaded_daemon_or_an_unknown_user_refuses(self) -> None:
        loaded = self.handover("quiesce nobody com.mineworld.test /nonexistent.plist", FAKE_LOADED="0")
        self.assertEqual(loaded.returncode, 1)
        self.assertIn("still loaded after bootout", loaded.stderr)
        unknown = self.handover("quiesce mwci-no-such-user com.mineworld.test /nonexistent.plist")
        self.assertEqual(unknown.returncode, 1)
        self.assertIn("cannot tell whether", unknown.stderr)

    def test_a_crontab_or_launch_agent_of_mwci_refuses_the_first_hand_over(self) -> None:
        crontab = self.root / "crontab"
        crontab.write_text('#!/bin/sh\nprintf "%s" "$FAKE_CRON"\nexit "${FAKE_CRON_RC:-0}"\n', encoding="utf-8")
        crontab.chmod(0o755)
        call = f"no_persistence mwci {self.home}"
        none = self.handover(call, QUIESCE_CRONTAB=str(crontab), FAKE_CRON="crontab: no crontab for mwci", FAKE_CRON_RC="1")
        self.assertEqual(none.returncode, 0, none.stderr)
        job = self.handover(call, QUIESCE_CRONTAB=str(crontab), FAKE_CRON="* * * * * /tmp/x")
        self.assertEqual(job.returncode, 1)
        self.assertIn("has a crontab", job.stderr)
        unreadable = self.handover(call, QUIESCE_CRONTAB=str(crontab), FAKE_CRON="crontab: tmp: Permission denied", FAKE_CRON_RC="1")
        self.assertEqual(unreadable.returncode, 1)
        self.assertIn("cannot read mwci's crontab", unreadable.stderr)
        (self.home / "Library" / "LaunchAgents").mkdir(parents=True)
        (self.home / "Library" / "LaunchAgents" / "x.plist").touch()
        agent = self.handover(call, QUIESCE_CRONTAB=str(crontab), FAKE_CRON="crontab: no crontab for mwci", FAKE_CRON_RC="1")
        self.assertEqual(agent.returncode, 1)
        self.assertIn("has LaunchAgents", agent.stderr)

    def test_a_process_after_the_build_discards_the_directory(self) -> None:
        built = self.root / "built"
        (built / "bin").mkdir(parents=True)
        (built / "bin" / "tool").write_text("x", encoding="utf-8")
        foreign = self.handover(f"strict_handback {ME} com.mineworld.test /nonexistent.plist {built}")
        self.assertEqual(foreign.returncode, 1)
        self.assertIn("outlived the build", foreign.stderr)
        self.assertFalse(built.exists(), "a directory a foreign process may have written was kept")
        self.assertIn(f"-KILL -u {ME}", (self.root / "pkills").read_text())
        built.mkdir()
        quiet = self.handover(f"strict_handback nobody com.mineworld.test /nonexistent.plist {built}")
        self.assertEqual(quiet.returncode, 0, quiet.stderr)
        self.assertTrue(built.exists())
        loaded = self.handover(f"strict_handback nobody com.mineworld.test /nonexistent.plist {built}", FAKE_LOADED="0")
        self.assertEqual(loaded.returncode, 1)
        self.assertFalse(built.exists())

    def test_anything_not_roots_alone_refuses(self) -> None:
        tree = self.root / "tree"
        (tree / "_work").mkdir(parents=True)
        (tree / "bin").write_text("x", encoding="utf-8")
        self.assertEqual(self.handover(f"owned_by_only {ME} {tree}").returncode, 0)
        refused = self.handover(f"owned_by_only root {tree}")
        self.assertEqual(refused.returncode, 1)
        self.assertIn("not root's alone", refused.stderr)
        (tree / "_work" / "setuid").write_text("x", encoding="utf-8")
        (tree / "_work" / "setuid").chmod(0o4755)
        self.assertEqual(self.handover(f"owned_by_only {ME} {tree}").returncode, 1, "a set-uid file passed")
        self.assertEqual(self.handover(f"owned_by_only {ME} {tree} {tree}/_work").returncode, 0, "the allowed leaf")


class Preflight(Sandbox):
    """Preflight refuses a changed owner or mode and each persistence route; --dry-run never refuses."""

    def preflight(self, *args: str, **extra: str) -> subprocess.CompletedProcess[str]:
        env = dict(self.env, **extra)
        return run([str(self.libexec / "preflight"), *args], env, timeout=60)

    def setUp(self) -> None:
        super().setUp()
        for f in [p for p in self.libexec.iterdir() if p.is_file()]:
            f.chmod(0o755)
        self.libexec.chmod(0o755)

    def misses(self, result: subprocess.CompletedProcess[str]) -> list[str]:
        return [line for line in result.stdout.splitlines() if line.startswith("MISS:")]

    def test_the_kit_files_and_the_installed_gate(self) -> None:
        result = self.preflight("--dry-run")
        self.assertEqual(result.returncode, 0)
        misses = "\n".join(self.misses(result))
        self.assertNotIn(str(self.libexec), misses, result.stdout)
        self.assertIn("ok: the installed event-gate refuses a fork", result.stdout)
        self.assertIn(f"ok: {JQ} is Apple-signed", result.stdout)

    def test_a_changed_mode_or_owner_refuses(self) -> None:
        (self.libexec / "job-started").chmod(0o775)
        result = self.preflight()
        self.assertEqual(result.returncode, 1)
        self.assertIn(f"MISS: {self.libexec}/job-started is '{ME} 775', want '{ME} 755'", result.stdout)
        result = self.preflight("--dry-run", MWCI_ROOT_OWNER="root")
        self.assertEqual(result.returncode, 0)
        for f in ("event-gate", "job-started", "job-completed", "slot-holder"):
            self.assertIn(f"MISS: {self.libexec}/{f} is '{ME} ", result.stdout)

    def test_a_changed_jq_or_gate_refuses(self) -> None:
        unsigned = self.root / "jq"
        unsigned.write_text("#!/bin/sh\nexit 0\n", encoding="utf-8")
        unsigned.chmod(0o755)
        self.assertIn(f"MISS: {unsigned} is missing or not Apple-signed",
                      self.preflight("--dry-run", MWCI_JQ=str(unsigned)).stdout)
        (self.libexec / "event-gate").write_text("#!/bin/sh\nexit 0\n", encoding="utf-8")
        self.assertIn("MISS: the installed event-gate does not refuse fork code", self.preflight("--dry-run").stdout)

    def test_each_persistence_route_refuses(self) -> None:
        self.assertIn("ok: no persistence route", self.preflight("--dry-run").stdout)
        (self.home / ".profile").touch()
        self.assertIn("MISS: a persistence route", self.preflight("--dry-run").stdout)
        (self.home / ".profile").unlink()
        (self.home / ".cargo" / "bin").mkdir(parents=True)
        (self.home / ".cargo" / "bin" / "git").touch()
        self.assertIn("MISS: a persistence route", self.preflight("--dry-run").stdout)
        shutil.rmtree(self.home / ".cargo")
        self.assertIn("MISS: a persistence route", self.preflight("--dry-run", MWCI_FAKE_CRONTAB="@reboot x").stdout)


class Cutover(Sandbox):
    """§3 C1, A-LR-3: a lane running the OLD script, past its PAUSE check before the cut-over, never takes
    a slot during or after the drain; the running jobs' slots are refilled as they end."""

    def test_an_old_waiter_never_takes_a_slot(self) -> None:
        old = self.root / "cast-slots"
        old.mkdir()
        shutil.copy(KIT / "tests" / "with-slot.old.sh", old / "with-slot.sh")
        env = dict(self.env, MINEWORLD_OLD_SLOTS=str(old), HOME=str(self.root))
        marker = self.root / "waiter-ran"
        # Two running jobs hold slot-1 and slot-2 for 4 s; a general waiter is past its PAUSE check.
        jobs = [self.spawn(["sh", str(old / "with-slot.sh"), "sleep", "4"], env) for _ in range(2)]
        self.assertTrue(wait_for(lambda: (old / "slot-1/pid").exists() and (old / "slot-2/pid").exists(), 5))
        waiter = self.spawn(["sh", str(old / "with-slot.sh"), "touch", str(marker)], env)
        time.sleep(1)
        cutover = self.spawn([str(KIT / "slot-cutover")], env)
        out, err = cutover.communicate(timeout=30)
        self.assertEqual(cutover.returncode, 0, out + err)
        for job in jobs:
            job.wait(timeout=5)
        for i in (1, 2, 3, 4):
            self.assertTrue((old / f"slot-{i}").is_dir())
            self.assertFalse((old / f"slot-{i}/pid").exists(), f"slot-{i} still names a holder")
        self.assertTrue((old / "PAUSE").exists() and (old / "MOVED").exists() and (self.slots / "PAUSE").exists())
        self.assertEqual((old / "with-slot.sh").read_text(), WITH_SLOT.read_text())
        self.assertIn("Lanes waiting on the old script", out)
        time.sleep(12)  # past the waiter's next 10 s pass
        self.assertIsNone(waiter.poll(), "the old waiter left its loop")
        self.assertFalse(marker.exists(), "the old waiter took a slot")


def main() -> None:
    if "--mutant" in sys.argv:
        index = sys.argv.index("--mutant")
        if sys.argv[index + 1] != "old-with-slot":
            raise SystemExit("unknown mutant")
        del sys.argv[index : index + 2]
        Slots.script = KIT / "tests" / "with-slot.old.sh"
        sys.argv += ["-k", "Slots"]
    if sys.platform != "darwin":
        print("note: written for macOS (ps, jq, stat -f); other systems may fail for environmental reasons")
    unittest.main()


if __name__ == "__main__":
    main()
