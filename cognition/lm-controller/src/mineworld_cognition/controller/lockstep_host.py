"""The cognition side of the lockstep exchange: `hello` → `ready`, then `step`s until `bye` (§4.2, `ARC-383`).

```text
hello    seats must be lm seats of the decision JSON; each LockstepSeat opens its home → ready{cursors}
step     the named seat steps; each request is a `submit`, answered by the run's `answer` → done{handback}
bye      every seat closes (counters logged), the router closes (a `record` cassette is finished) → exit 0
fatal    a model unavailable past its retries, a cassette miss, a frame out of turn → fatal{reason} → exit 1
```

Frames are read from and written to a `Channel`. The process's own standard output carries frames only: `serve`'s
entry moves every other write to standard error before the first frame (`StdioChannel.claim`).
"""

from __future__ import annotations

import asyncio
import os
import sys
from collections.abc import Sequence
from pathlib import Path
from typing import BinaryIO, Protocol

from mineworld_sdk.errors import MalformedFrame
from mineworld_sdk.wire.contract import ActionRequest
from mineworld_sdk.wire.ids import EntityKey
from mineworld_sdk.wire.lockstep import (
    LOCKSTEP_VERSION,
    Answer,
    Bye,
    ChildFrame,
    Done,
    Fatal,
    Hello,
    HostFrame,
    Ready,
    Step,
    Submit,
    decode_host,
    encode,
)

from mineworld_cognition.config import CognitionConfig
from mineworld_cognition.controller.assignment import LmSeat
from mineworld_cognition.controller.homes import SeatHomes
from mineworld_cognition.controller.lockstep import LockstepSeat
from mineworld_cognition.errors import ConfigError
from mineworld_cognition.gateway import ModelUnavailable, Router
from mineworld_cognition.memory.retention.assisted import SummaryUnavailable
from mineworld_cognition.record import CassetteMiss


class LockstepBroken(Exception):
    """The run sent something this turn does not take; the exchange cannot go on."""


class Channel(Protocol):
    async def read(self) -> str | None:
        """The next line, or `None` at the end of input."""
        ...

    def write(self, line: str) -> None: ...


class StdioChannel:
    """Frames over this process's stdin and the file descriptor that was its stdout."""

    def __init__(self, reader: BinaryIO, writer: BinaryIO) -> None:
        self._reader = reader
        self._writer = writer

    @staticmethod
    def claim() -> StdioChannel:
        """Takes standard output for frames and sends every other write there (a stray `print`, a library's
        notice) to standard error, so nothing but a frame can reach the run."""
        sys.stdout.flush()
        frames = os.fdopen(os.dup(sys.stdout.fileno()), "wb", buffering=0)
        os.dup2(sys.stderr.fileno(), sys.stdout.fileno())
        sys.stdout = sys.stderr
        return StdioChannel(sys.stdin.buffer, frames)

    async def read(self) -> str | None:
        line = await asyncio.to_thread(self._reader.readline)
        return None if not line else line.decode("utf-8")

    def write(self, line: str) -> None:
        self._writer.write(line.encode("utf-8") + b"\n")
        self._writer.flush()


class Exchange:
    """The turn on this side: what the run may send next, everything else refused by name."""

    def __init__(self, channel: Channel) -> None:
        self._channel = channel

    async def next(self, *expected: type[Hello | Step | Answer | Bye]) -> HostFrame:
        line = await self._channel.read()
        if line is None:
            raise LockstepBroken("the run closed its end before `bye`")
        try:
            frame = decode_host(line)
        except MalformedFrame as error:
            raise LockstepBroken(f"not a lockstep frame: {error}") from None
        if not isinstance(frame, expected):
            names = " or ".join(f"`{kind.__name__.lower()}`" for kind in expected)
            raise LockstepBroken(f"a `{frame.t}` frame out of turn (awaiting {names})")
        return frame

    def send(self, frame: ChildFrame) -> None:
        self._channel.write(encode(frame))


async def serve(
    config: CognitionConfig,
    assigned: Sequence[LmSeat],
    *,
    router: Router,
    store_dir: Path,
    channel: Channel,
) -> int:
    """Serves one run. Returns the exit status: 0 after `bye`, 1 after `fatal`."""
    exchange = Exchange(channel)
    homes = SeatHomes(store_dir, config.memory)
    seats: dict[str, LockstepSeat] = {}
    try:
        hello = await exchange.next(Hello)
        assert isinstance(hello, Hello)
        seats = _seats(config, assigned, hello, router=router, homes=homes, store_dir=store_dir)
        cursors = {EntityKey(key): await seat.open() for key, seat in seats.items()}
        exchange.send(Ready(t="ready", version=LOCKSTEP_VERSION, cursors=cursors))
        while True:
            frame = await exchange.next(Step, Bye)
            if isinstance(frame, Bye):
                return 0
            assert isinstance(frame, Step)
            seat = seats.get(str(frame.seat))
            if seat is None:
                raise LockstepBroken(f"a `step` for seat {frame.seat}, which `hello` did not name")
            handback = await seat.step(frame, _submitting(exchange, frame.seat))
            exchange.send(Done(t="done", seat=frame.seat, handback=handback))
    except (
        LockstepBroken,
        ModelUnavailable,
        CassetteMiss,
        SummaryUnavailable,
        ConfigError,
    ) as error:
        seat_key = getattr(error, "seat", None)
        exchange.send(
            Fatal(
                t="fatal",
                seat=None if seat_key is None else EntityKey(str(seat_key)),
                reason=f"{type(error).__name__}: {error}",
            )
        )
        print(f"[cognition] lockstep stopped: {error}", file=sys.stderr, flush=True)
        return 1
    finally:
        for seat in seats.values():
            seat.close()
        homes.close()


def _seats(
    config: CognitionConfig,
    assigned: Sequence[LmSeat],
    hello: Hello,
    *,
    router: Router,
    homes: SeatHomes,
    store_dir: Path,
) -> dict[str, LockstepSeat]:
    """One `LockstepSeat` per seat `hello` names, each an `lm` seat of the decision JSON; refused by name otherwise.
    A version other than this one's is refused too."""
    if hello.version != LOCKSTEP_VERSION:
        raise LockstepBroken(
            f"the run speaks lockstep version {hello.version}; this process speaks {LOCKSTEP_VERSION}"
        )
    by_key = {str(seat.key): seat for seat in assigned}
    seats: dict[str, LockstepSeat] = {}
    for named in hello.seats:
        lm = by_key.get(str(named.seat))
        if lm is None:
            raise ConfigError(
                f"hello names seat {named.seat}, which the decision JSON does not assign to lm"
            )
        seats[str(named.seat)] = LockstepSeat(
            config,
            lm,
            router=router,
            homes=homes,
            store_dir=store_dir,
            instance=hello.world_instance,
            entity=named.entity,
            stride_s=hello.stride,
        )
    return seats


def _submitting(exchange: Exchange, seat: EntityKey):  # noqa: ANN202 - a closure over the turn
    async def submit(request: ActionRequest) -> Answer:
        exchange.send(Submit(t="submit", seat=seat, request=request))
        frame = await exchange.next(Answer)
        assert isinstance(frame, Answer)
        if frame.seat != seat:
            raise LockstepBroken(f"an `answer` for seat {frame.seat} while {seat} was stepped")
        return frame

    return submit
