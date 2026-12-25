"""Paired lookup experiment for Linux. Requires k6, git and the Rust toolchain."""

import argparse
import json
import os
import platform
import shutil
import statistics
import subprocess
import tempfile
import time
from datetime import UTC, datetime
from pathlib import Path

from catalog import ARTICLES, BINARY, ROOT, entry, serve

BASE = "f8b32cd998007cc383050412693f5b38338ab7af"
REPO = "crates/mod-catalog/src/infrastructure/in_memory_repo.rs"


def build(folder):
    subprocess.run(
        ["cargo", "build", "--locked", "--release", "-p", "app-server"],
        cwd=folder,
        env=dict(os.environ, CARGO_TARGET_DIR=str(folder / "target")),
        check=True,
    )


def build_pair(work):
    # Keep the same middleware, toolchain and dependency versions in both binaries.
    for name in ["Cargo.toml", "Cargo.lock"]:
        shutil.copy(ROOT / name, work)
    shutil.copytree(ROOT / "crates", work / "crates")
    original = subprocess.check_output(["git", "show", f"{BASE}:{REPO}"], cwd=ROOT)
    (work / REPO).write_bytes(original)
    build(work)
    shutil.copy(work / "target/release/app-server", work / "linear")
    build(ROOT)
    if BINARY.read_bytes() == (work / "linear").read_bytes():
        raise RuntimeError("Both binaries are identical, check Cargo build directories")
    return {"linear": work / "linear", "indexed": BINARY}


def cpu_time(pid):
    stats = Path(f"/proc/{pid}/stat").read_text().split()
    return (int(stats[13]) + int(stats[14])) / os.sysconf("SC_CLK_TCK")


def measure(binary, config, report):
    rows = config["rows"]
    with serve(binary) as client:
        pid = client.process.pid
        for index in range(rows):
            client.publish(entry(index))
        for index in range(400):
            key = index * 7919 % rows
            assert client.get(f"{ARTICLES}/case-{key}") == entry(key)
        env = dict(
            os.environ,
            PORT=str(client.port),
            ROWS=str(rows),
            VUS=str(config["vus"]),
            STAGE_SECONDS=str(config["seconds"]),
            REPORT=str(report),
            K6_NO_USAGE_REPORT="true",
            NO_PROXY="127.0.0.1",
            no_proxy="127.0.0.1",
        )
        report.unlink(missing_ok=True)
        start_cpu, start = cpu_time(pid), time.monotonic()
        subprocess.run(
            ["k6", "run", "--quiet", str(ROOT / "bench/catalog.js")],
            env=env,
            check=True,
            timeout=config["seconds"] + 45,
        )
        elapsed = time.monotonic() - start
        cpu = cpu_time(pid) - start_cpu
        result = json.loads(report.read_text())
        status = Path(f"/proc/{pid}/status").read_text().splitlines()
        peak_kib = int(
            next(line for line in status if line.startswith("VmHWM:")).split()[1]
        )
        result.update(
            server_cpu_cores=round(cpu / elapsed, 3),
            server_cpu_us_per_request=round(1e6 * cpu / result["requests"], 3),
            server_peak_rss_kib=peak_kib,
        )
        metrics = client.get("/metrics")
        assert (
            "catalog_request_duration_seconds_bucket" in metrics
            and "case-" not in metrics
        )
        assert result["requests"] > 0 and peak_kib < 64 * 1024
        return result


def main():
    parser = argparse.ArgumentParser()
    parser.add_argument(
        "--quick", action="store_true", help="one short indexed run for CI"
    )
    parser.add_argument("--out", type=Path)
    args = parser.parse_args()
    config = (
        {"rows": 1000, "seconds": 5, "vus": 4, "pairs": 1}
        if args.quick
        else {"rows": 10000, "seconds": 20, "vus": 8, "pairs": 3}
    )
    runs = []
    with tempfile.TemporaryDirectory() as folder:
        work = Path(folder)
        if args.quick:
            build(ROOT)
            binaries = {"indexed": BINARY}
        else:
            binaries = build_pair(work)
        for pair in range(config["pairs"]):
            names = list(binaries) if pair % 2 == 0 else list(reversed(binaries))
            for name in names:
                result = measure(binaries[name], config, work / "summary.json")
                runs.append(dict(variant=name, pair=pair + 1, **result))
                print(runs[-1], flush=True)
    medians = {}
    for name in binaries:
        samples = [row for row in runs if row["variant"] == name]
        medians[name] = {k: statistics.median(r[k] for r in samples) for k in result}
    data = {
        "utc": datetime.now(UTC).isoformat(timespec="seconds"),
        "os": platform.system(),
        "architecture": platform.machine(),
        "cpus": len(os.sched_getaffinity(0)),
        "rust": subprocess.check_output(["rustc", "--version"], text=True).strip(),
        "k6": subprocess.check_output(["k6", "version"], text=True).strip(),
        "linear_adapter_commit": None if args.quick else BASE,
        "config": config,
        "medians": medians,
        "runs": runs,
    }
    print(json.dumps(medians, indent=2))
    if args.out:
        args.out.write_text(json.dumps(data, indent=2) + "\n")


if __name__ == "__main__":
    main()
