"""Bounded real AT-SPI action/structure test, not Orca speech qualification."""
import argparse
import json
import os
from pathlib import Path
import signal
import subprocess
import time

import gi
gi.require_version("Atspi", "2.0")
from gi.repository import Atspi, Gio, GLib  # noqa: E402

LIMIT = 500

def activate_test_bus():
    # Only run inside the disposable CI dbus-run-session, never on a user's desktop.
    bus = Gio.bus_get_sync(Gio.BusType.SESSION, None)
    for prop in ("IsEnabled", "ScreenReaderEnabled"):
        bus.call_sync("org.a11y.Bus", "/org/a11y/bus",
                      "org.freedesktop.DBus.Properties", "Set",
                      GLib.Variant("(ssv)", ("org.a11y.Status", prop, GLib.Variant("b", True))),
                      None, Gio.DBusCallFlags.NONE, 5000, None)
    return True


def app_for_pid(pid):
    desktop = Atspi.get_desktop(0)
    for i in range(min(desktop.get_child_count(), 100)):
        try:
            app = desktop.get_child_at_index(i)
            if app and app.get_process_id() == pid:
                return app
        except Exception:
            continue
    return None

def tree(app):
    # Breadth-first and bounded. Never enumerate the full virtual row set.
    queue = [app]
    out = []
    nodes = []
    while queue and len(out) < LIMIT:
        node = queue.pop(0)
        try:
            name = node.get_name()
            role = node.get_role_name()
            state = node.get_state_set()
            text = ""
            try:
                iface = node.get_text_iface()
                if iface:
                    text = iface.get_text(0, min(512, iface.get_character_count()))
            except Exception:
                pass
            out.append({"name": name, "text": text, "role": role,
                        "focusable": state.contains(Atspi.StateType.FOCUSABLE),
                        "focused": state.contains(Atspi.StateType.FOCUSED),
                        "showing": state.contains(Atspi.StateType.SHOWING)})
            nodes.append(node)
            remaining = max(0, LIMIT - len(out) - len(queue))
            for i in range(min(node.get_child_count(), remaining)):
                try:
                    child = node.get_child_at_index(i)
                    if child:
                        queue.append(child)
                except Exception:
                    pass
        except Exception:
            pass
    return out, nodes

def perform(app, button, expected):
    report = {"button": button, "expected": expected, "action": False, "state_match": False}
    try:
        data, nodes = tree(app)
        target = next((n for d, n in zip(data, nodes) if d["name"] == button and "button" in d["role"].lower()), None)
        if target is None:
            report["reason"] = "No named button in bounded accessible tree"
            return report
        action = target.get_action_iface()
        if not action or action.get_n_actions() == 0:
            report["reason"] = "Button has no accessibility action"
            return report
        idx = next((i for i in range(action.get_n_actions()) if action.get_action_name(i).lower() in ("click", "press", "activate")), 0)
        report["action_name"] = action.get_action_name(idx)
        report["action"] = bool(action.do_action(idx))
        deadline = time.monotonic() + 8
        while time.monotonic() < deadline:
            time.sleep(0.25)
            data, _ = tree(app)
            if any(v.strip() == expected or v.startswith(expected + ", ")
                   for d in data for v in (d["name"] or "", d["text"] or "")):
                report["state_match"] = True
                break
        if not report["state_match"]:
            report["reason"] = "Expected accessible state not observed"
            report["observed_text"] = [{"name": d["name"], "text": d["text"], "role": d["role"]}
                                       for d in data if d["name"] or d["text"]][:35]
    except Exception as e:
        report["reason"] = str(e)
    return report

def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("binary", type=Path)
    parser.add_argument("output", type=Path)
    parser.add_argument("--extended", action="store_true", help="Run settings and filter probes")
    parser.add_argument("--activate-private-bus", action="store_true",
                        help="Enable AT-SPI on a disposable CI session bus only")
    args = parser.parse_args()
    result = {"kind": "AT-SPI virtual desktop, no Orca speech", "result": "blocked", "steps": []}
    p = None
    try:
        if args.activate_private_bus:
            result["test_bus_activated"] = activate_test_bus()
        Atspi.init()
        with args.output.with_suffix(".log").open("w") as log:
            p = subprocess.Popen([str(args.binary.resolve())], stdout=log, stderr=subprocess.STDOUT, start_new_session=True)
            deadline = time.monotonic() + 25
            app = None
            while time.monotonic() < deadline and p.poll() is None:
                app = app_for_pid(p.pid)
                if app:
                    break
                time.sleep(0.25)
            if app is None:
                result["reason"] = "No AT-SPI application registered for launched PID"
            else:
                result["result"] = "tested"
                time.sleep(1)
                result["tree"], _ = tree(app)
                cases = [
                    ("Next", "Synthetic game 21"),
                    ("Last", "Synthetic game 1000000"),
                    ("First", "Synthetic game 1"),
                    ("Start work", "Completed: 1000000 / 1000000; checksum 500000500000"),
                    ("Chart preview", "Import: 80 units"),
                    ("Board preview", "Starting position; White to move. White at bottom. No square selected."),
                    ("Flip board", "Starting position; White to move. Black at bottom. No square selected."),
                ]
                if args.extended:
                    cases += [
                    ("Game table", "1000000 logical rows"),
                    ("Toggle even IDs", "500000 logical rows"),
                    ("Toggle even IDs", "1000000 logical rows"),
                    ("Settings", "Text scale 100%"),
                    ("150% text", "Text scale 150%"),
                    ("100% text", "Text scale 100%"),
                    ]
                for button, expected in cases:
                    result["steps"].append(perform(app, button, expected))
    except Exception as e:
        result["reason"] = str(e)
    finally:
        if p is not None:
            try:
                os.killpg(p.pid, signal.SIGTERM)
            except ProcessLookupError:
                pass
            try:
                p.wait(timeout=5)
            except subprocess.TimeoutExpired:
                os.killpg(p.pid, signal.SIGKILL)
                p.wait()
        args.output.write_text(json.dumps(result, indent=2) + "\n")
        print(json.dumps({k:v for k,v in result.items() if k != "tree"}, indent=2))
    return 0

if __name__ == "__main__":
    raise SystemExit(main())
