#!/usr/bin/env python3
"""Runs every test of the workspace, the test programs side by side.

    tools/test.py                     all crates
    tools/test.py -p loom-io          one crate (repeatable)
    tools/test.py -p loom-io -- toc   only tests whose name contains "toc"
    tools/test.py --speed             the timing tests, optimised and one at a time

`cargo test` runs one test program after the other. This builds them all
first and then starts them together, the slowest of the last run first, so that
the slowest one sets the time.
Doc tests run as well. The exit code is 1 if anything fails.
"""

import argparse
import json
import os
import re
import signal
import subprocess
import sys
import time
from concurrent.futures import ThreadPoolExecutor

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
CORES = os.cpu_count() or 4
# How long every program took the last time, to start the slow ones first.
TIMES = os.path.join(os.environ.get("CARGO_TARGET_DIR") or os.path.join(ROOT, "target"), "test-times.json")


def timed(packages):
    """Cargo's arguments for the programs with tests called speed…, and nothing else."""
    out = []
    for crate in sorted(os.listdir(os.path.join(ROOT, "crates"))):
        name = "storyloom" if crate == "app" else f"loom-{crate}"
        if packages and name not in packages:
            continue
        for folder, _, files in os.walk(os.path.join(ROOT, "crates", crate)):
            for file in files:
                path = os.path.join(folder, file)
                if not file.endswith(".rs") or "fn speed" not in open(path, encoding="utf-8").read():
                    continue
                parts = os.path.relpath(path, os.path.join(ROOT, "crates", crate)).split(os.sep)
                # tests/board.rs is the program board, and so is everything in tests/board/.
                target = ["--test", parts[1].removesuffix(".rs")] if parts[0] == "tests" else ["--lib"]
                if (name, target) not in out:
                    out.append((name, target))
    return out


def build(packages, jobs):
    """Builds the test programs: [(name, program, folder of its crate)]."""
    command = ["cargo", "test", "--no-run", "--message-format=json-render-diagnostics"]
    command += packages or ["--workspace"]
    if jobs:
        command += ["-j", str(jobs)]
    done = subprocess.run(command, cwd=ROOT, stdout=subprocess.PIPE, text=True)
    if done.returncode:
        sys.exit(done.returncode)
    programs = []
    for line in done.stdout.splitlines():
        message = json.loads(line)
        if message.get("reason") == "compiler-artifact" and message.get("executable"):
            if message["profile"]["test"]:
                folder = os.path.dirname(message["manifest_path"])
                target = message["target"]
                kind = "" if "test" in target["kind"] else f" ({target['kind'][0]})"
                name = f"{os.path.basename(folder)}/{target['name']}{kind}"
                programs.append((name, message["executable"], folder))
    return programs


def run(name, command, folder, env):
    start = time.monotonic()
    done = subprocess.run(
        command, cwd=folder, env=env, text=True,
        stdin=subprocess.DEVNULL, stdout=subprocess.PIPE, stderr=subprocess.STDOUT,
    )
    output = done.stdout
    if done.returncode < 0:
        output += f"\npanicked: the program was ended by {signal.Signals(-done.returncode).name}\n"
    return name, done.returncode, output, time.monotonic() - start


def speed(options):
    """Builds the timing tests together and runs them one after the other, with nothing beside."""
    programs = []
    for name in dict.fromkeys(name for name, _ in timed(options.package)):
        targets = [part for crate, target in timed([name]) for part in target]
        programs += build(["-p", name, "--profile", "speed", *targets], options.jobs)
    failed = []
    for name, program, folder in programs:
        env = dict(os.environ, CARGO_MANIFEST_DIR=folder, RUST_TEST_THREADS="1")
        command = [program, "--ignored", "--nocapture", *(options.filter or ["speed"])]
        name, code, output, seconds = run(name, command, folder, env)
        if "running 0 tests" not in output:
            print(f"== {name} ({seconds:.1f} s)\n{output.strip()}", flush=True)
        if code:
            failed.append(name)
    print(f"{len(failed)} programs too slow {failed or ''}")
    sys.exit(1 if failed or not programs else 0)


def main():
    parser = argparse.ArgumentParser(description=__doc__.split("\n")[0])
    parser.add_argument("-p", "--package", action="append", default=[])
    parser.add_argument("-j", "--jobs", type=int, help="build jobs")
    parser.add_argument("--together", type=int, default=max(2, CORES // 2), help="programs at a time")
    parser.add_argument("filter", nargs="*", help="passed on to the test programs")
    parser.add_argument("--speed", action="store_true", help="run the timing tests instead")
    options = parser.parse_args()
    if options.speed:
        return speed(options)
    packages = [part for name in options.package for part in ("-p", name)]

    start = time.monotonic()
    programs = build(packages, options.jobs)
    print(f"built in {time.monotonic() - start:.1f} s", flush=True)
    start = time.monotonic()
    threads = max(2, min(4, CORES))
    work = []
    for name, program, folder in programs:
        env = dict(os.environ, CARGO_MANIFEST_DIR=folder, RUST_TEST_THREADS=str(threads))
        work.append((name, [program, *options.filter], folder, env))
    if not options.filter:
        docs = ["cargo", "test", "--doc", *(packages or ["--workspace"])]
        work.append(("doc tests", docs, ROOT, dict(os.environ)))

    try:
        with open(TIMES) as file:
            times = json.load(file)
    except (OSError, ValueError):
        times = {}
    # New programs count as slow.
    work.sort(key=lambda job: -times.get(job[0], 1e9))

    passed = ignored = 0
    failed = []
    with ThreadPoolExecutor(options.together) as pool:
        for name, code, output, seconds in pool.map(lambda job: run(*job), work):
            for good, skipped in re.findall(r"(\d+) passed; \d+ failed; (\d+) ignored", output):
                passed += int(good)
                ignored += int(skipped)
            if not options.filter:
                times[name] = round(seconds, 1)
            print(f"{'ok  ' if code == 0 else 'FAIL'} {seconds:6.1f} s  {name}", flush=True)
            if code:
                failed.append(name)
                print(output, flush=True)
    with open(TIMES, "w") as file:
        json.dump(times, file, indent=1)
    print(f"tests took {time.monotonic() - start:.1f} s")
    print(f"{passed} passed, {ignored} ignored, {len(failed)} programs failed {failed or ''}")
    sys.exit(1 if failed or not passed else 0)


if __name__ == "__main__":
    main()
