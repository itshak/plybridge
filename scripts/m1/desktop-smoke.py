"""Actual GPUI fixture workflow, accessibility API action, keyboard and screenshots."""
import importlib.util
import json
import os
from pathlib import Path
import signal
import subprocess
import sys
import tempfile
import time

spec = importlib.util.spec_from_file_location("lab_atspi", "scripts/linux/atspi-smoke.py")
at = importlib.util.module_from_spec(spec)
spec.loader.exec_module(at)
desktop, cli, output = (Path(p).resolve() for p in sys.argv[1:])
output.mkdir(parents=True, exist_ok=True)
report = {"status": "failed", "environment": "Disposable X11 and AT-SPI; not full reader certification"}
fixture = Path("crates/conversion/tests/fixtures/annotated.pgn").resolve()
process = None
try:
    at.activate_test_bus()
    at.Atspi.init()
    with tempfile.TemporaryDirectory() as temp, (output / "desktop.log").open("w") as log:
        dest = Path(temp) / "gui.plybyte"
        process = subprocess.Popen([str(desktop), str(fixture), str(dest)], stdout=log, stderr=subprocess.STDOUT, start_new_session=True)
        deadline = time.monotonic() + 35
        app = None
        while time.monotonic() < deadline and process.poll() is None:
            app = at.app_for_pid(process.pid)
            if app:
                data, nodes = at.tree(app)
                if any("Alice Example" in str(d) for d in data):
                    break
            time.sleep(0.25)
        else:
            raise RuntimeError("Real preview was not observed in the accessible tree")
        windows = subprocess.check_output(["xdotool", "search", "--onlyvisible", "--pid", str(process.pid)], text=True).split()
        window = windows[0]
        subprocess.run(["xdotool", "windowsize", window, "1160", "820"], check=True)
        subprocess.run(["xdotool", "windowfocus", window], check=True)
        time.sleep(0.5)
        subprocess.run(["import", "-window", window, str(output / "desktop-preview.png")], check=True)
        report["preview_tree"], _ = at.tree(app)
        subprocess.run(["xdotool", "key", "--window", window, "Tab"], check=True)
        time.sleep(0.3)
        report["tab_focus"] = [d for d in at.tree(app)[0] if d["focused"]]
        subprocess.run(["xdotool", "key", "--window", window, "shift+Tab"], check=True)
        time.sleep(0.3)
        report["reverse_tab_focus"] = [d for d in at.tree(app)[0] if d["focused"]]
        report["convert_action"] = at.perform(app, "Start conversion", "Completed: 3 records; verification passed; 0 lost fields.")
        if not dest.is_file():
            raise RuntimeError("GUI did not publish a native database")
        report["equivalence"] = json.loads(subprocess.check_output([str(cli), "--json", "verify", str(fixture), str(dest)], text=True))
        assert report["equivalence"]["equal"] and report["equivalence"]["source_records"] == 3
        time.sleep(0.5)
        report["outcome_tree"], _ = at.tree(app)
        subprocess.run(["import", "-window", window, str(output / "desktop-completed.png")], check=True)
        assert report["convert_action"]["action"] and report["convert_action"]["state_match"], report["convert_action"]
        assert report["tab_focus"] and report["reverse_tab_focus"], "Keyboard focus not observed"
        report["status"] = "passed"
except Exception as exc:
    report["error"] = str(exc)
finally:
    if process and process.poll() is None:
        os.killpg(process.pid, signal.SIGTERM)
        try:
            process.wait(timeout=5)
        except subprocess.TimeoutExpired:
            os.killpg(process.pid, signal.SIGKILL)
            process.wait()
    (output / "desktop-smoke.json").write_text(json.dumps(report, indent=2) + "\n")
    print(json.dumps({k: v for k, v in report.items() if not k.endswith("_tree")}, indent=2))
sys.exit(0 if report["status"] == "passed" else 1)
