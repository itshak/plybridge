"""X11 window/process smoke; not physical-hardware or AT qualification."""
import argparse
import json
import os
from pathlib import Path
import signal
import subprocess
import time


def tree_rss(pid):
    entries = [tuple(map(int, line.split())) for line in
               subprocess.check_output(["ps", "-e", "-o", "pid=,ppid=,rss="], text=True).splitlines()]
    pids = {pid}
    while True:
        next_pids = pids | {p for p, parent, _ in entries if parent in pids}
        if next_pids == pids:
            return sum(rss for p, _, rss in entries if p in pids)
        pids = next_pids


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("binary", type=Path)
    parser.add_argument("output", type=Path)
    args = parser.parse_args()
    result = {"kind": "xvfb-window-smoke", "status": "failed",
              "limitations": "Virtual X11/software graphics; no AT, interaction, or physical performance claim."}
    args.output.parent.mkdir(parents=True, exist_ok=True)
    log = args.output.with_suffix(".log")
    process = None
    try:
        with log.open("w") as sink:
            start = time.monotonic()
            process = subprocess.Popen([str(args.binary.resolve())], stdout=sink,
                                       stderr=subprocess.STDOUT, start_new_session=True)
            while time.monotonic() - start < 30:
                if process.poll() is not None:
                    raise RuntimeError(f"process exited: {process.returncode}")
                windows = subprocess.run(["xdotool", "search", "--onlyvisible", "--pid", str(process.pid)],
                                         text=True, capture_output=True)
                if windows.returncode == 0 and windows.stdout.strip():
                    result["window_discovery_ms"] = round((time.monotonic() - start) * 1000)
                    result["window_ids"] = windows.stdout.split()
                    break
                time.sleep(0.1)
            else:
                raise RuntimeError("no visible X11 window with the application's PID")
            time.sleep(2)
            if process.poll() is not None:
                raise RuntimeError(f"process exited after window discovery: {process.returncode}")
            result["process_tree_rss_kib"] = tree_rss(process.pid)
            result["status"] = "passed"
    except Exception as exc:
        result["reason"] = str(exc)
    finally:
        if process is not None:
            try:
                os.killpg(process.pid, signal.SIGTERM)
            except ProcessLookupError:
                pass
            try:
                process.wait(timeout=5)
            except subprocess.TimeoutExpired:
                os.killpg(process.pid, signal.SIGKILL)
                process.wait()
        args.output.write_text(json.dumps(result, indent=2) + "\n")
        print(json.dumps(result, indent=2))
    return 0 if result["status"] == "passed" else 1


if __name__ == "__main__":
    raise SystemExit(main())
