"""A Windows Job Object around one bridged CLI's process tree, so a timeout kills the tree at once (ARC-60 I-B4).

`kill_tree` used to run `taskkill /T /F` as a process of its own and await it; on a loaded Windows runner that took
about 2.4 s, past AB-5's bound (`pr-s10-p5b-hosted-subscriptions.md`: `Failed(timeout)` within 2 s, both pids gone
within 3 s; run 47654915448). A Job Object is the operating system's own tree: the child is assigned to it right after
it is created, every process it creates afterwards is in it too, and `TerminateJobObject` ends them all in one call,
with nothing to spawn.

What it does not cover, stated rather than hidden:

- a process the child creates *before* it is assigned. The window is between `CreateProcess` returning and the
  assignment a few lines later, while the child's own runtime is still starting (an interpreter or `node` takes tens
  of milliseconds before it can create anything); such a process would outlive the call, so `kill_tree` still runs
  `taskkill /T /F` when the job cannot be made at all;
- a process created with `CREATE_BREAKAWAY_FROM_JOB`: the job does not allow breaking away
  (`JOB_OBJECT_LIMIT_BREAKAWAY_OK` is not set), so Windows refuses that creation; the CLI's own spawn fails instead
  of escaping.

The job is not `KILL_ON_JOB_CLOSE`: a CLI that finished on its own is treated as on POSIX (its process group is not
signalled after a clean exit). Standard library only (`ctypes`); nothing here is imported off Windows.
"""

from __future__ import annotations

import ctypes
import sys
from ctypes import wintypes

if sys.platform != "win32":  # pragma: no cover - imported only on Windows (`cli_bridge.kill_tree`)
    raise ImportError("winjob is Windows-only")

_kernel32 = ctypes.WinDLL("kernel32", use_last_error=True)

_PROCESS_SET_QUOTA = 0x0100
_PROCESS_TERMINATE = 0x0001
_TERMINATED = 1
"""The exit code `TerminateJobObject` gives every process in the job: a killed CLI, as `taskkill /F` leaves it."""

_kernel32.CreateJobObjectW.argtypes = (wintypes.LPVOID, wintypes.LPCWSTR)
_kernel32.CreateJobObjectW.restype = wintypes.HANDLE
_kernel32.OpenProcess.argtypes = (wintypes.DWORD, wintypes.BOOL, wintypes.DWORD)
_kernel32.OpenProcess.restype = wintypes.HANDLE
_kernel32.AssignProcessToJobObject.argtypes = (wintypes.HANDLE, wintypes.HANDLE)
_kernel32.AssignProcessToJobObject.restype = wintypes.BOOL
_kernel32.TerminateJobObject.argtypes = (wintypes.HANDLE, wintypes.UINT)
_kernel32.TerminateJobObject.restype = wintypes.BOOL
_kernel32.CloseHandle.argtypes = (wintypes.HANDLE,)
_kernel32.CloseHandle.restype = wintypes.BOOL


class Job:
    """One job holding one CLI's tree. `terminate` ends every process in it; `close` releases the handle."""

    def __init__(self, handle: int) -> None:
        self._handle: int | None = handle

    def terminate(self) -> bool:
        """Ends every process in the job; whether Windows accepted it."""
        if self._handle is None:
            return False
        return bool(_kernel32.TerminateJobObject(self._handle, _TERMINATED))

    def close(self) -> None:
        if self._handle is not None:
            _kernel32.CloseHandle(self._handle)
            self._handle = None


def contain(pid: int) -> Job | None:
    """A new job with process `pid` assigned to it, or `None` when Windows refuses any step (the caller then kills
    the tree as before). Nothing is left open on a refusal."""
    job = _kernel32.CreateJobObjectW(None, None)
    if not job:
        return None
    process = _kernel32.OpenProcess(_PROCESS_SET_QUOTA | _PROCESS_TERMINATE, False, pid)
    if not process:
        _kernel32.CloseHandle(job)
        return None
    try:
        if not _kernel32.AssignProcessToJobObject(job, process):
            _kernel32.CloseHandle(job)
            return None
    finally:
        _kernel32.CloseHandle(process)
    return Job(job)
