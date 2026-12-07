"""Native CLI fixture smoke; no private files and no synthetic production path."""
import json
from pathlib import Path
import subprocess
import sys
import tempfile

binary, out = map(Path, sys.argv[1:])
binary = binary.resolve()
out.mkdir(parents=True, exist_ok=True)
fixture = Path("crates/conversion/tests/fixtures/annotated.pgn").resolve()
def run(*args):
    p = subprocess.run([str(binary), "--json", *map(str, args)], capture_output=True, text=True)
    if p.returncode:
        raise RuntimeError(f"{args[0]} failed ({p.returncode}): {p.stdout}\n{p.stderr}")
    return json.loads(p.stdout)
with tempfile.TemporaryDirectory() as temp:
    directory = Path(temp)
    db = directory / "fixture.plybyte"
    pgn = directory / "export.pgn"
    report = {"inspection": run("inspect", fixture), "import": run("convert", fixture, db),
              "native_inspection": run("inspect", db), "export": run("convert", db, pgn),
              "verify": run("verify", fixture, pgn)}
    assert report["import"]["outcome"] == report["export"]["outcome"] == "completed"
    assert report["verify"]["equal"] and report["verify"]["source_records"] == 3
    assert report["native_inspection"]["record_count"] == 3
    for key in ("import", "export"):
        # No ephemeral machine paths needed in public fixture evidence.
        report[key]["plan"]["source"] = Path(report[key]["plan"]["source"]).name
        report[key]["plan"]["destination"] = Path(report[key]["plan"]["destination"]).name
    (out / "cli-roundtrip.json").write_text(json.dumps(report, indent=2) + "\n")
