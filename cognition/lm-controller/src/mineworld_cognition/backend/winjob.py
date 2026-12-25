"""A Windows Job Object around one bridged CLI's process tree, so a timeout kills the tree at once (ARC-60 I-B4).

`kill_tree` used to run `taskkill /T /F` as a process of its own and await it; on a loaded Windows runner the call
took 3.375 s against AB-5's 2 s (`pr-s10-p5b-hosted-subscriptions.md`: `Failed(timeout)` within 2 s, both pids gone
within 3 s; run 47654915448). A Job Object is the operating system's own tree: every process created by a member is a
member, and `TerminateJobObject` ends them all in one call, with nothing to spawn.

**No process escapes before the assignment.** The child is created suspended (`CREATE_SUSPENDED`, passed through
`asyncio.create_subprocess_exec` to `CreateProcess`), assigned to the job, and only then resumed (`contain_suspended`),
so it cannot create anything outside the job. `Popen` closes the child's thread handle, so the suspended thread is
found by a thread snapshot (`CreateToolhelp32Snapshot`) and resumed through `OpenThread`.

**Breaking away is refused.** The job does not set `JOB_OBJECT_LIMIT_BREAKAWAY_OK`, so a creation with
`CREATE_BREAKAWAY_FROM_JOB` fails rather than escapes.

**A refusal is never silent.** If Windows refuses a step (creating, opening, assigning, terminating), the child is
still resumed, the step and its `WinError` are written once per process to standard error, `fallbacks()` counts it, and
`kill_tree` falls back to `taskkill /T /F`.

**Not kill-on-close, by choice:** parity with POSIX, where a CLI that finished on its own is not signalled and a
crashed gateway's tree was never killed either; I-B4 concerns the timeout and cancellation path.

Standard library only (`ctypes`); this module is imported only on Windows.
"""

from __future__ import annotations

import ctypes
import sys
from ctypes import wintypes

if sys.platform != "win32":  # pragma: no cover - imported only on Windows (`cli_bridge.job_for`)
    raise ImportError("winjob is Windows-only")

_kernel32 = ctypes.WinDLL("kernel32", use_last_error=True)

CREATE_SUSPENDED = 0x00000004
_PROCESS_SET_QUOTA = 0x0100
_PROCESS_TERMINATE = 0x0001
_THREAD_SUSPEND_RESUME = 0x0002
_TH32CS_SNAPTHREAD = 0x00000004
_INVALID_HANDLE_VALUE = wintypes.HANDLE(-1).value
_RESUME_FAILED = 0xFFFFFFFF
_TERMINATED = 1
"""The exit code `TerminateJobObject` gives every process in the job: a killed CLI, as `taskkill /F` leaves it."""

_refusals = {"count": 0, "said": 0}
"""How many job steps Windows refused in this process, and whether that was said (once)."""


class _ThreadEntry(ctypes.Structure):
    _fields_ = (
        ("dwSize", wintypes.DWORD),
        ("cntUsage", wintypes.DWORD),
        ("th32ThreadID", wintypes.DWORD),
        ("th32OwnerProcessID", wintypes.DWORD),
        ("tpBasePri", wintypes.LONG),
        ("tpDeltaPri", wintypes.LONG),
        ("dwFlags", wintypes.DWORD),
    )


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
_kernel32.CreateToolhelp32Snapshot.argtypes = (wintypes.DWORD, wintypes.DWORD)
_kernel32.CreateToolhelp32Snapshot.restype = wintypes.HANDLE
_kernel32.Thread32First.argtypes = (wintypes.HANDLE, ctypes.POINTER(_ThreadEntry))
_kernel32.Thread32First.restype = wintypes.BOOL
_kernel32.Thread32Next.argtypes = (wintypes.HANDLE, ctypes.POINTER(_ThreadEntry))
_kernel32.Thread32Next.restype = wintypes.BOOL
_kernel32.OpenThread.argtypes = (wintypes.DWORD, wintypes.BOOL, wintypes.DWORD)
_kernel32.OpenThread.restype = wintypes.HANDLE
_kernel32.ResumeThread.argtypes = (wintypes.HANDLE,)
_kernel32.ResumeThread.restype = wintypes.DWORD


def fallbacks() -> int:
    """How many times this process fell back to `taskkill` because Windows refused a job step."""
    return _refusals["count"]


def _refused(step: str) -> None:
    """Counts a fallback and says it, with the step and Windows' own error, once per process."""
    _refusals["count"] += 1
    error = ctypes.WinError(ctypes.get_last_error())
    if not _refusals["said"]:
        _refusals["said"] = 1
        print(
            f"[cognition] the CLI bridge's job object: {step} refused ({error}); "
            "the tree is killed by taskkill instead",
            file=sys.stderr,
            flush=True,
        )


class Job:
    """One job holding one CLI's tree. `terminate` ends every process in it; `close` releases the handle."""

    def __init__(self, handle: int) -> None:
        self._handle: int | None = handle

    def terminate(self) -> bool:
        """Ends every process in the job; whether Windows accepted it (a refusal is counted and said)."""
        if self._handle is None:
            return False
        if _kernel32.TerminateJobObject(self._handle, _TERMINATED):
            return True
        _refused("TerminateJobObject")
        return False

    def close(self) -> None:
        if self._handle is not None:
            _kernel32.CloseHandle(self._handle)
            self._handle = None


def _resume(pid: int) -> str | None:
    """Resumes every thread of `pid` (a suspended child has one). `None` when one was resumed; otherwise what failed,
    with Windows' error read at the failing call (before any other call can overwrite it)."""
    snapshot = _kernel32.CreateToolhelp32Snapshot(_TH32CS_SNAPTHREAD, 0)
    if not snapshot or snapshot == _INVALID_HANDLE_VALUE:
        return f"CreateToolhelp32Snapshot: {ctypes.WinError(ctypes.get_last_error())}"
    failed = "no thread of the process was found"
    try:
        entry = _ThreadEntry()
        entry.dwSize = ctypes.sizeof(_ThreadEntry)
        more = _kernel32.Thread32First(snapshot, ctypes.byref(entry))
        while more:
            if entry.th32OwnerProcessID == pid:
                thread = _kernel32.OpenThread(_THREAD_SUSPEND_RESUME, False, entry.th32ThreadID)
                if not thread:
                    failed = f"OpenThread: {ctypes.WinError(ctypes.get_last_error())}"
                else:
                    try:
                        if _kernel32.ResumeThread(thread) != _RESUME_FAILED:
                            return None
                        failed = f"ResumeThread: {ctypes.WinError(ctypes.get_last_error())}"
                    finally:
                        _kernel32.CloseHandle(thread)
            more = _kernel32.Thread32Next(snapshot, ctypes.byref(entry))
    finally:
        _kernel32.CloseHandle(snapshot)
    return failed


def _assigned(pid: int) -> Job | None:
    job = _kernel32.CreateJobObjectW(None, None)
    if not job:
        _refused("CreateJobObject")
        return None
    process = _kernel32.OpenProcess(_PROCESS_SET_QUOTA | _PROCESS_TERMINATE, False, pid)
    if not process:
        _refused("OpenProcess")
        _kernel32.CloseHandle(job)
        return None
    try:
        if not _kernel32.AssignProcessToJobObject(job, process):
            _refused("AssignProcessToJobObject")
            _kernel32.CloseHandle(job)
            return None
    finally:
        _kernel32.CloseHandle(process)
    return Job(job)


def contain_suspended(pid: int) -> Job | None:
    """Assigns the suspended process `pid` to a new job, then resumes it. `None` when Windows refused the job (the
    child is resumed all the same, and the caller kills its tree by `taskkill`). A child that cannot be resumed is a
    `RuntimeError`: it would hang the call until its timeout."""
    job = _assigned(pid)
    failed = _resume(pid)
    if failed is not None:
        if job is not None:
            job.terminate()
            job.close()
        raise RuntimeError(f"the suspended CLI process {pid} could not be resumed: {failed}")
    return job
