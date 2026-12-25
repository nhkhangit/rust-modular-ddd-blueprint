"""Rehearse a read split, a lagged copy, a crash, fallback and a rebuild."""

import argparse
import json
import time
from datetime import UTC, datetime
from http.client import HTTPException
from pathlib import Path

from catalog import ARTICLES, entry, serve


def sync(snapshot, reader):
    # The example API has an append-only, publication-ordered list.
    copied = reader.get()
    if snapshot[: len(copied)] != copied:
        raise RuntimeError("The read model diverged. Stop copying and rebuild.")
    for row in snapshot[len(copied) :]:
        reader.publish(row)
    return len(snapshot) - len(copied)


class ReadSplit:
    def __init__(self, writer, reader):
        self.writer = writer
        self.reader = reader
        self.share = 0
        self.candidate_reads = 0
        self.fallbacks = 0

    def promote(self, percent):
        if self.writer.get() != self.reader.get():
            self.share = 0
            return False
        self.share = percent
        return True

    def get(self, index):
        path = f"{ARTICLES}/case-{index}"
        if index % 100 < self.share:
            try:
                row = self.reader.get(path)
                self.candidate_reads += 1
                return row
            except (HTTPException, OSError, RuntimeError):
                self.share = 0
                self.fallbacks += 1
        return self.writer.get(path)


def exercise():
    with serve() as writer, serve() as candidate:
        split = ReadSplit(writer, candidate)
        for index in range(200):
            writer.publish(entry(index))
        snapshot = writer.get()
        for index in range(200, 220):
            writer.publish(entry(index))
        copied = sync(snapshot, candidate)
        blocked = not split.promote(10)
        assert blocked
        # There is exactly one writer. Pause appends for catch-up and cutover.
        catch_up = sync(writer.get(), candidate)
        assert sync(writer.get(), candidate) == 0
        assert split.promote(10)
        for index in range(200):
            assert split.get(index) == entry(index)
        canary = split.candidate_reads
        assert canary == 20 and split.promote(100)
        for index in range(220):
            assert split.get(index) == entry(index)
        assert split.candidate_reads == 240
        started = time.monotonic()
        candidate.process.kill()
        candidate.process.wait(timeout=5)
        assert split.get(219) == entry(219)
        fallback_ms = (time.monotonic() - started) * 1000
        assert split.share == 0 and split.fallbacks == 1
        writer.publish(entry(220))
        for index in range(221):
            assert split.get(index) == entry(index)
        with serve() as replacement:
            rebuilt = sync(writer.get(), replacement)
            assert replacement.get() == writer.get()
            assert rebuilt == 221 and catch_up == 20
            return {
                "utc": datetime.now(UTC).isoformat(timespec="seconds"),
                "platform": "two release Axum processes on Linux loopback",
                "snapshot_copied": copied,
                "promotion_blocked_while_stale": blocked,
                "delta_copied": catch_up,
                "canary_reads_of_200": canary,
                "promoted_reads": split.candidate_reads - canary,
                "fallbacks": split.fallbacks,
                "kill_to_first_success_ms": round(fallback_ms, 3),
                "reads_checked_after_rollback": 221,
                "new_rows_rebuilt": rebuilt,
                "mismatches": 0,
            }


if __name__ == "__main__":
    parser = argparse.ArgumentParser()
    parser.add_argument("--out", type=Path)
    args = parser.parse_args()
    result = json.dumps(exercise(), indent=2)
    print(result)
    if args.out:
        args.out.write_text(result + "\n")
