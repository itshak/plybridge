"""Real X11 keyboard/dialog and native conversion tests; disposable fixture data only."""
import hashlib
import importlib.util
import json
import os
from pathlib import Path
import shutil
import signal
import subprocess
import sys
import tempfile
import time
from PIL import Image

spec = importlib.util.spec_from_file_location("lab_atspi", "scripts/linux/atspi-smoke.py")
at = importlib.util.module_from_spec(spec)
spec.loader.exec_module(at)
desktop, cli, out = (Path(p).resolve() for p in sys.argv[1:])
fixture = Path("crates/conversion/tests/fixtures/annotated.pgn").resolve()
out.mkdir(parents=True, exist_ok=True)
report = {"status": "failed", "checks": {}, "environment": "Disposable X11 / AT-SPI / OS file chooser; no simulated dialog"}
checks = report["checks"]
proc = None


def wait(fn, description, seconds=20):
    deadline = time.monotonic() + seconds
    while time.monotonic() < deadline:
        value = fn()
        if value:
            return value
        time.sleep(.15)
    raise AssertionError(description)


def xdo(*args):
    return subprocess.check_output(["xdotool", *map(str, args)], text=True).strip()


def windows(title):
    p = subprocess.run(["xdotool", "search", "--onlyvisible", "--name", title], capture_output=True, text=True)
    return p.stdout.split()


def nodes():
    return at.tree(app)[0]


def has(text):
    return any(text in (n["name"] or "") or text in (n["text"] or "") for n in nodes())


def focused():
    return [n["name"] for n in nodes() if n["focused"]]


def key(*keys):
    xdo("key", "--clearmodifiers", *keys)


def navigate(name):
    for _ in range(30):
        if name in focused():
            return
        key("Tab")
        time.sleep(.15)
    raise AssertionError(f"Tab did not reach {name}; focused={focused()}")


def press(name):
    navigate(name)
    key("Return")


def dialog(title, path=None):
    # RFD's Linux portal has the requested title; its real Zenity fallback
    # currently does not forward the title. Identify a newly visible native
    # chooser rather than assuming the fallback uses the requested name.
    def chooser():
        candidates = []
        for win in windows(".*"):
            if win in baseline_windows or win == main_window:
                continue
            try:
                geometry = dict(line.split("=", 1) for line in xdo("getwindowgeometry", "--shell", win).splitlines() if "=" in line)
                width, height = int(geometry["WIDTH"]), int(geometry["HEIGHT"])
                name = xdo("getwindowname", win)
                # GTK may expose a tiny named utility window before the real
                # chooser. Select the new large mapped window, not that helper.
                if width >= 250 and height >= 180:
                    candidates.append((width * height, win, name))
            except (subprocess.CalledProcessError, KeyError, ValueError):
                continue
        return max(candidates)[1] if candidates else None
    win = wait(chooser, f"No real {title} dialog")
    checks.setdefault("dialog_windows", []).append({"operation": title, "window_title": xdo("getwindowname", win)})
    xdo("windowfocus", "--sync", win)
    time.sleep(.7)
    if path is None:
        key("Escape")
    else:
        key("ctrl+l")
        time.sleep(.3)
        key("ctrl+a")
        xdo("type", "--clearmodifiers", "--", str(path))
        time.sleep(.3)
        key("Return")
        time.sleep(.8)
        if win in windows(".*"):
            key("Return")
    try:
        wait(lambda: win not in windows(".*"), f"{title} dialog did not close")
    except AssertionError:
        subprocess.run(["import", "-window", win, str(out / "native-dialog-failure.png")], check=False)
        checks["visible_windows_at_failure"] = [{"id": w, "name": xdo("getwindowname", w)} for w in windows(".*")]
        raise
    xdo("windowfocus", "--sync", main_window)
    time.sleep(.3)


def screenshot(name):
    subprocess.run(["import", "-window", main_window, str(out / name)], check=True)


def control_rect(name, role=None):
    data, elements = at.tree(app)
    for item, element in zip(data, elements):
        if item["name"] == name and (role is None or item["role"] == role):
            comp = element.get_component_iface()
            if comp:
                rect = comp.get_extents(at.Atspi.CoordType.SCREEN)
                geo = dict(line.split("=", 1) for line in xdo("getwindowgeometry", "--shell", main_window).splitlines() if "=" in line)
                x, y = rect.x - int(geo["X"]), rect.y - int(geo["Y"])
                return (x, y, rect.width, rect.height, int(geo["WIDTH"]), int(geo["HEIGHT"]))
    return None


def visible_control(name):
    rect = control_rect(name, "push button") or control_rect(name, "button")
    if not rect:
        return False
    x, y, w, h, width, height = rect
    return w > 0 and h > 0 and x >= -2 and y >= -2 and x+w <= width+2 and y+h <= height+2


def header_contrast(screenshot_name):
    rect = control_rect("Game", "column header")
    assert rect, "Game column header geometry unavailable"
    x, y, w, h, width, height = rect
    assert 0 <= x < x+w <= width and 0 <= y < y+h <= height, rect
    im = Image.open(out / screenshot_name).convert("RGB")
    # Ignore the border and measure the actually rendered letter strokes against
    # the dominant dark cell background. Percentile avoids isolated artifacts.
    rgb = list(im.crop((x+4, y+4, x+w-4, y+h-4)).getdata())
    def linear(v):
        v = v / 255.0
        return v/12.92 if v <= .04045 else ((v+.055)/1.055)**2.4
    lum = sorted(.2126*linear(r)+.7152*linear(g)+.0722*linear(b) for r,g,b in rgb)
    background, text = lum[len(lum)//2], lum[int(.99*(len(lum)-1))]
    contrast = (text+.05)/(background+.05)
    assert contrast >= 4.5, f"Dark preview header rendered contrast {contrast:.2f}:1"
    return round(contrast, 2)


def verify(a, b):
    result = json.loads(subprocess.check_output([str(cli), "--json", "verify", str(a), str(b)], text=True))
    assert result["equal"], result
    return result


try:
    at.activate_test_bus()
    at.Atspi.init()
    with tempfile.TemporaryDirectory(prefix="plybridge-desktop-m1-") as tmp, (out / "desktop-extended.log").open("w") as log:
        directory = Path(tmp)
        source = directory / "source.pgn"
        native = directory / "converted.plybyte"
        exported = directory / "exported.pgn"
        receipt = directory / "receipt.json"
        shutil.copyfile(fixture, source)
        before = hashlib.sha256(source.read_bytes()).hexdigest()
        proc = subprocess.Popen([str(desktop)], cwd=directory, stdout=log, stderr=subprocess.STDOUT, start_new_session=True)
        app = wait(lambda: at.app_for_pid(proc.pid), "No accessible GPUI application", 35)
        main_window = wait(lambda: windows("^PlyBridge.*Convert$"), "No GPUI window")[0]
        xdo("windowsize", main_window, 1160, 820)
        xdo("windowfocus", "--sync", main_window)
        wait(lambda: has("Select a local PGN"), "No initial workspace")
        baseline_windows = set(windows(".*"))
        # A real open dialog is cancelled, then reopened using keyboard traversal.
        press("Open source…")
        dialog("Open source")
        wait(lambda: "Open source…" in focused(), "Focus not restored after cancelling source dialog")
        checks["cancel_open_focus"] = True
        press("Open source…")
        dialog("Open source", source)
        wait(lambda: has("Alice Example"), "Real source preview missing")
        wait(lambda: "Open source…" in focused(), "Focus not restored after inspection")
        checks["source_dialog_focus"] = True
        press("Choose destination…")
        dialog("Choose destination", native)
        wait(lambda: has("Path preflight passed"), "Destination preflight missing")
        wait(lambda: "Choose destination…" in focused(), "Destination focus not restored")
        checks["destination_dialog_focus"] = True
        press("Start conversion")
        wait(lambda: has("Completed: 3 records; verification passed; 0 lost fields."), "Keyboard conversion did not complete")
        checks["keyboard_import"] = verify(source, native)
        press("Export receipt")
        dialog("Export receipt", receipt)
        wait(lambda: has("Receipt exported."), "Receipt export did not finish")
        wait(lambda: "Export receipt" in focused(), "Receipt focus not restored")
        saved = json.loads(receipt.read_text())
        assert saved["outcome"] == "completed" and saved["verification"]["equal"]
        checks["receipt_dialog_focus"] = True
        screenshot("desktop-receipt.png")
        # Reopen the real native output and export from the very same desktop session.
        press("Open source…")
        dialog("Open source", native)
        wait(lambda: has("plybyte-native") and has("Alice Example"), "Native preview missing")
        press("Choose destination…")
        dialog("Choose destination", exported)
        wait(lambda: has("Path preflight passed"), "Export preflight missing")
        press("Start conversion")
        wait(lambda: has("Completed: 3 records; verification passed; 0 lost fields."), "Reverse GUI conversion failed")
        checks["keyboard_export"] = verify(source, exported)
        assert hashlib.sha256(source.read_bytes()).hexdigest() == before
        checks["source_unchanged"] = True
        screenshot("desktop-reverse.png")
        # Application theme only, no system preference changes.
        if has("Dark appearance"):
            press("Dark appearance")
        wait(lambda: has("Light appearance"), "Dark appearance state missing")
        screenshot("desktop-dark.png")
        checks["dark_appearance"] = True
        checks["dark_header_contrast_approx"] = header_contrast("desktop-dark.png")
        for percent in (125, 150, 175, 200):
            press("Larger text")
            wait(lambda: has(f"Text size {percent}%"), f"No {percent}% text state")
        screenshot("desktop-dark-200.png")
        checks["text_200"] = True
        checks["dark_header_200_contrast_approx"] = header_contrast("desktop-dark-200.png")
        # At enlarged text, tab to the lower section and check the actual
        # focused control is in the window, not merely in the accessibility tree.
        navigate("Choose destination…")
        wait(lambda: visible_control("Choose destination…"), "Focused destination control outside enlarged viewport")
        screenshot("desktop-200-destination-focus.png")
        key("Return")
        large_export = directory / "large-export.pgn"
        dialog("Choose destination", large_export)
        wait(lambda: has("Path preflight passed"), "Enlarged export preflight missing")
        navigate("Start conversion")
        wait(lambda: visible_control("Start conversion"), "Focused start control outside enlarged viewport")
        key("Return")
        wait(lambda: has("Completed: 3 records; verification passed; 0 lost fields."), "Enlarged export failed")
        checks["keyboard_export_200"] = verify(source, large_export)
        screenshot("desktop-200-completed.png")
        for percent in (175, 150, 125, 100):
            press("Smaller text")
            wait(lambda: has(f"Text size {percent}%"), f"No {percent}% text state")
        press("Light appearance")
        wait(lambda: has("Dark appearance"), "Light appearance state missing")
        # Cancellation of actual native conversion; fixture is intentionally large enough to observe progress.
        long_source = directory / "cancel-source.pgn"
        cancelled = directory / "cancelled.plybyte"
        long_source.write_text('[Event "Cancellation fixture"]\n[Result "*"]\n\n1. e4 e5 2. Nf3 *\n\n' * 40000)
        long_hash = hashlib.sha256(long_source.read_bytes()).hexdigest()
        press("Open source…")
        dialog("Open source", long_source)
        wait(lambda: has("Cancellation fixture"), "Long source preview missing")
        press("Choose destination…")
        dialog("Choose destination", cancelled)
        wait(lambda: has("Path preflight passed"), "Cancellation destination preflight missing")
        press("Start conversion")
        wait(lambda: has("Cancel operation"), "No Cancel button during conversion")
        press("Cancel operation")
        wait(lambda: has("Cancelled:"), "No cancelled terminal outcome", 30)
        assert not cancelled.exists()
        assert not list(directory.glob(".plybridge-stage-*"))
        assert hashlib.sha256(long_source.read_bytes()).hexdigest() == long_hash
        checks["gui_cancel"] = True
        screenshot("desktop-cancelled.png")
        report["status"] = "passed"
except Exception as exc:
    report["error"] = str(exc)
    if proc and proc.poll() is None:
        try:
            screenshot("desktop-extended-failure.png")
        except Exception:
            pass
finally:
    if proc and proc.poll() is None:
        os.killpg(proc.pid, signal.SIGTERM)
        try:
            proc.wait(timeout=5)
        except subprocess.TimeoutExpired:
            os.killpg(proc.pid, signal.SIGKILL)
            proc.wait()
    (out / "desktop-extended.json").write_text(json.dumps(report, indent=2) + "\n")
    print(json.dumps(report, indent=2))
sys.exit(0 if report["status"] == "passed" else 1)
