#!/usr/bin/env python3
"""Coordinate a read-only, registry-only rehearsal of the 14 ForcePly archives.

Inputs are exact archives from hosted qualification, an immutable manifest of
their source SHA/checksum, and clean source checkouts. This tool never publishes.
Run final qualification on GitHub Actions; inventory-only is diagnostic.
"""
import argparse
import contextlib
import hashlib
import http.server
import json
import os
import pathlib
import re
import subprocess
import tarfile
import tempfile
import threading
import tomllib
import urllib.error
import urllib.request

GIGA = ("gigachess", "0.5.1")
FOUNDATION = {"chessdb": "0.4.0", "chessdb-exec": "0.4.0", "chessdb-conformance": "0.4.0"}
VERSIONS = {**FOUNDATION, **dict.fromkeys(("cbvault-format", "cbvault-chess", "cbvault", "cbvault-cli"), "0.6.0"),
            "scidvault": "0.2.0",
            **dict.fromkeys(("plybyte-core", "plybyte-lmdb-sys", "plybyte-heed3", "plybyte-index", "plybyte-native", "plybyte"), "0.3.0")}
GIGA_SHA = "76dab009047e4e852b204f230fa4eb25ac49e82c"
GIGA_HASH = "22c969da2e614fc4d78290ac210ccd406aa9c7d739896bdca9e9d16819118c5c"
FORBIDDEN_FIXTURES = {"cbvault-fixtures", "plybyte-conformance", "chessdb-core-poc"}
FORBIDDEN = FORBIDDEN_FIXTURES | {"chesscore", "shakmaty"}

def require(ok, message):
    if not ok:
        raise ValueError(str(message))

def digest(data):
    return hashlib.sha256(data).hexdigest()

def run(*args, cwd, env=None, capture=False):
    return subprocess.run([str(x) for x in args], cwd=cwd, env=env, check=True,
                          text=True, stdout=subprocess.PIPE if capture else None).stdout

def dependencies(manifest):
    for target, tables in [(None, manifest), *manifest.get("target", {}).items()]:
        for table, kind in (("dependencies", "normal"), ("dev-dependencies", "dev"), ("build-dependencies", "build")):
            for name, raw in tables.get(table, {}).items():
                dep = {"version": raw} if isinstance(raw, str) else raw
                yield name, dep, kind, target

def archive_record(path, name, version, item):
    require(path.is_file(), f"missing archive: {path.name}")
    raw = path.read_bytes()
    require(re.fullmatch(r"[0-9a-f]{40}", item["source"]), (name, "missing immutable source"))
    require(digest(raw) == item["sha256"], (name, "archive checksum"))
    prefix = path.name.removesuffix(".crate")
    with tarfile.open(path) as tar:
        members = tar.getmembers()
        require(all(m.isfile() or m.isdir() for m in members), (name, "unexpected archive member kind"))
        require(all(pathlib.PurePosixPath(m.name).parts[0] == prefix and
                    ".." not in pathlib.PurePosixPath(m.name).parts for m in members), (name, "member path"))
        require(len({m.name for m in members}) == len(members), (name, "duplicate members"))
        data = {m.name.removeprefix(prefix+"/"): tar.extractfile(m).read() for m in members if m.isfile()}
    m = tomllib.loads(data["Cargo.toml"].decode())
    vcs = json.loads(data[".cargo_vcs_info.json"])
    require(vcs["git"]["sha1"] == item["source"] and not vcs["git"].get("dirty"), (name, "source VCS", vcs))
    require((m["package"]["name"], m["package"]["version"]) == (name, version), (name, "normalized package identity"))
    require("patch" not in m and "replace" not in m, (name, "normalized overrides"))
    require(any(k == "LICENSE" or k.startswith("LICENSE-") or k.startswith("LICENSE.") for k in data), (name, "missing license"))
    deps = []
    for alias, dep, kind, target in dependencies(m):
        actual = dep.get("package", alias)
        require("path" not in dep and "git" not in dep and not dep.get("registry"), (name, alias, "non-registry dependency"))
        require(actual not in FORBIDDEN_FIXTURES and (kind == "dev" or actual not in FORBIDDEN), (name, actual, "nonpublish fixture or second core"))
        deps.append({"name": alias, "req": dep["version"], "features": dep.get("features", []),
                     "optional": dep.get("optional", False), "default_features": dep.get("default-features", True),
                     "target": target, "kind": kind, "registry": None, "package": dep.get("package")})
    if "Cargo.lock" in data:
        for pkg in tomllib.loads(data["Cargo.lock"].decode()).get("package", []):
            require(pkg["name"] not in FORBIDDEN_FIXTURES, (name, pkg["name"], "nonpublish lock dependency"))
            src = pkg.get("source")
            require((src and src.startswith("registry+")) or (pkg["name"], pkg["version"]) == (name, version),
                    (name, pkg["name"], "non-registry archive lock source"))
    index = {"name": name, "vers": version, "deps": deps, "cksum": item["sha256"],
             "features": {}, "features2": m.get("features", {}), "v": 2, "yanked": False,
             "links": m["package"].get("links"), "rust_version": m["package"].get("rust-version")}
    return index, vcs, {k: digest(v) for k, v in sorted(data.items())}

def cross_archive_lock_audit(paths, expected):
    """Exact coordinated versions and checksums, including archived lockfiles.

    Cargo may ignore library lockfiles in a fresh consumer. That does not make
    a library archive built against a different upstream archive acceptable.
    This gate independently inspects every archived lock before rehearsal.
    """
    findings = []
    checked = []
    for (name, version), path in sorted(paths.items()):
        prefix = path.name.removesuffix(".crate")
        with tarfile.open(path) as tar:
            lock_member = prefix + "/Cargo.lock"
            if lock_member not in tar.getnames():
                findings.append({"archive": name, "reason": "missing Cargo.lock"})
                continue
            lock = tomllib.loads(tar.extractfile(lock_member).read().decode())
        seen = set()
        for dep in lock.get("package", []):
            dn = dep["name"]
            if dn not in expected:
                continue
            if dn == name and dep["version"] == version and not dep.get("source"):
                continue
            want = expected[dn]
            row = {"archive": name, "dependency": dn, "version": dep["version"],
                   "source": dep.get("source"), "checksum": dep.get("checksum"),
                   "expected_version": want["version"], "expected_checksum": want["sha256"]}
            checked.append(row)
            if (dn in seen or dep["version"] != want["version"] or
                not str(dep.get("source", "")).startswith("registry+") or
                dep.get("checksum") != want["sha256"]):
                findings.append({**row, "reason": "coordinated lock identity mismatch"})
            seen.add(dn)
    return {"checked_entries": len(checked), "checked": checked, "mismatches": findings,
            "passed": not findings}

def index_path(n):
    n = n.lower()
    if len(n) <= 2:
        return f"{len(n)}/{n}"
    if len(n) == 3:
        return f"3/{n[0]}/{n}"
    return f"{n[:2]}/{n[2:4]}/{n}"

def check_source(root, item, vcs):
    root = root.resolve()
    require(run("git", "rev-parse", "HEAD", cwd=root, capture=True).strip() == item["source"], (root, "source revision"))
    require(not run("git", "status", "--porcelain", cwd=root, capture=True).strip(), (root, "dirty source"))
    member = root / vcs.get("path_in_vcs", "") / "Cargo.toml"
    for path in {root / "Cargo.toml", member}:
        require(path.is_file(), (path, "missing source manifest"))
        m = tomllib.loads(path.read_text())
        require("patch" not in m and "replace" not in m, (path, "production source override"))
        tables = list(dependencies(m))
        for name, raw in m.get("workspace", {}).get("dependencies", {}).items():
            dep = {"version": raw} if isinstance(raw, str) else raw
            tables.append((name, dep, "workspace", None))
        for alias, dep, kind, _ in tables:
            require("git" not in dep, (path, alias, "git dependency"))
            if "path" in dep and kind not in ("dev", "workspace"):
                require("version" in dep, (path, alias, "unversioned production path"))

@contextlib.contextmanager
def sparse_registry(entries, paths):
    class Handler(http.server.BaseHTTPRequestHandler):
        def log_message(self, fmt, *args):
            pass
        def do_GET(self):
            path = self.path.split("?", 1)[0].lstrip("/")
            try:
                if path == "config.json":
                    raw = json.dumps({"dl": f"http://127.0.0.1:{self.server.server_port}/crates/{{crate}}/{{version}}/download"}).encode()
                elif path.startswith("crates/"):
                    _, n, v, last = path.split("/")
                    require(last == "download" and re.fullmatch(r"[A-Za-z0-9_-]+", n) and re.fullmatch(r"[A-Za-z0-9.+_-]+", v), "bad archive URL")
                    if (n, v) in paths:
                        raw = paths[n, v].read_bytes()
                    else:
                        with urllib.request.urlopen(f"https://static.crates.io/crates/{n}/{n}-{v}.crate", timeout=45) as res:
                            raw = res.read()
                else:
                    require(re.fullmatch(r"[a-z0-9_/-]+", path) and ".." not in path, "bad index path")
                    entry = entries.get(path)
                    try:
                        with urllib.request.urlopen("https://index.crates.io/" + path, timeout=45) as res:
                            raw = res.read()
                    except urllib.error.HTTPError as e:
                        if e.code != 404 or entry is None:
                            raise
                        raw = b""
                    if entry:
                        prior = [json.loads(line) for line in raw.splitlines() if line]
                        for old in prior:
                            if old["vers"] == entry["vers"]:
                                require(old["cksum"] == entry["cksum"] and not old["yanked"], "immutable registry conflict")
                        raw = ("".join(json.dumps(x, separators=(",", ":"))+"\n" for x in [*[x for x in prior if x["vers"] != entry["vers"]], entry])).encode()
                self.send_response(200)
                self.send_header("Content-Length", str(len(raw)))
                self.end_headers()
                self.wfile.write(raw)
            except urllib.error.HTTPError as e:
                self.send_error(e.code)
            except Exception as e:
                self.send_error(500, str(e))
    server = http.server.ThreadingHTTPServer(("127.0.0.1", 0), Handler)
    thread = threading.Thread(target=server.serve_forever, daemon=True)
    thread.start()
    try:
        yield f"sparse+http://127.0.0.1:{server.server_port}/"
    finally:
        server.shutdown()
        server.server_close()
        thread.join()

CONSUMER = """
use chessdb::read::{Database, PreparedOpeningExplorer};
fn require_driver<D: Database>() where for<'a> D::Session<'a>: PreparedOpeningExplorer {}
fn main() {
    require_driver::<cbvault::bridge::Database>();
    require_driver::<scidvault::Database>();
    require_driver::<plybyte::NativeDatabase>();
    let board = gigachess::Board::startpos();
    let position = chessdb::query::ExactPosition::from_board(&board);
    let _: plybyte::query::ExactPosition = position;
    println!("UNIFIED_REGISTRY_TYPE_IDENTITY_OK");
}
"""

def main():
    p = argparse.ArgumentParser(description=__doc__)
    p.add_argument("--manifest", type=pathlib.Path, required=True,
                   help="JSON keyed by crate name with version/source/sha256 (from hosted archive receipts)")
    p.add_argument("--archives", type=pathlib.Path, required=True)
    p.add_argument("--evidence", type=pathlib.Path, required=True)
    p.add_argument("--source-map", type=pathlib.Path,
                   help="JSON keyed by crate name with exact clean production checkout path")
    p.add_argument("--inventory-only", action="store_true")
    p.add_argument("--foundation-diagnostic", action="store_true", help="Only four existing foundation archives; never full rehearsal")
    a = p.parse_args()
    require(not a.foundation_diagnostic or a.inventory_only, "foundation diagnostic is inventory-only")
    versions = {GIGA[0]: GIGA[1], **(FOUNDATION if a.foundation_diagnostic else VERSIONS)}
    manifest = json.loads(a.manifest.read_text())
    sources = json.loads(a.source_map.read_text()) if a.source_map else {}
    require(a.inventory_only or set(sources) >= set(VERSIONS), "full rehearsal requires clean production checkout mapping")
    require(manifest["gigachess"]["source"] == GIGA_SHA and manifest["gigachess"]["sha256"] == GIGA_HASH, "published GigaChess identity")
    entries, paths, inventory = {}, {}, {}
    require({f.name for f in a.archives.glob("*.crate")} == {f"{n}-{v}.crate" for n,v in versions.items()}, "incorrect archive set (all 14 new archives plus published GigaChess required)")
    for n,v in versions.items():
        item = manifest[n]
        require(item["version"] == v, (n, "version"))
        path = (a.archives / f"{n}-{v}.crate").resolve()
        entry, vcs, members = archive_record(path, n, v, item)
        if n in sources:
            check_source(pathlib.Path(sources[n]), item, vcs)
        entries[index_path(n)] = entry
        paths[n,v] = path
        inventory[n] = {"version": v, "source": item["source"], "sha256": item["sha256"], "bytes": path.stat().st_size,
                        "vcs": vcs, "member_sha256": members, "normalized_dependencies": entry["deps"]}
    evidence = a.evidence.resolve()
    evidence.mkdir(parents=True, exist_ok=False)
    (evidence/"inventory.json").write_text(json.dumps(inventory, indent=2)+"\n")
    locks = cross_archive_lock_audit(paths, manifest)
    (evidence/"cross-archive-locks.json").write_text(json.dumps(locks, indent=2)+"\n")
    require(locks["passed"], f"{len(locks['mismatches'])} archived lock identity mismatches; see cross-archive-locks.json")
    if a.inventory_only:
        print("ARCHIVE_INVENTORY_ONLY_OK", len(inventory))
        return
    with tempfile.TemporaryDirectory(prefix="forceply-unified-rehearsal-") as temp, sparse_registry(entries, paths) as url:
        root = pathlib.Path(temp)
        home = root/"cargo-home"
        home.mkdir()
        (home/"config.toml").write_text('[source.crates-io]\nreplace-with = "staged"\n[source.staged]\nregistry = '+json.dumps(url)+'\n')
        env = {**os.environ, "CARGO_HOME": str(home), "CARGO_TARGET_DIR": str(root/"target"), "CARGO_INCREMENTAL": "0"}
        for key in tuple(env):
            if key.startswith("CARGO_REGISTRY") or key.startswith("CARGO_SOURCE"):
                env.pop(key)
        consumer = root/"consumer"
        (consumer/"src").mkdir(parents=True)
        text = '[package]\nname="forceply-unified-registry-consumer"\nversion="0.0.0"\nedition="2024"\nrust-version="1.88"\n[dependencies]\n'
        for n,v in versions.items():
            if n == "cbvault-cli":
                continue
            text += f'{n} = {{version="={v}", features=["native","cbvault"]}}\n' if n=="plybyte" else f'{n} = "={v}"\n'
        (consumer/"Cargo.toml").write_text(text)
        (consumer/"src/main.rs").write_text(CONSUMER)
        run("cargo", "generate-lockfile", cwd=consumer, env=env)
        meta = json.loads(run("cargo", "metadata", "--locked", "--format-version", "1", cwd=consumer, env=env, capture=True))
        lock = tomllib.loads((consumer/"Cargo.lock").read_text())
        for n,v in versions.items():
            if n == "cbvault-cli":
                continue
            ps = [x for x in meta["packages"] if x["name"]==n]
            ls = [x for x in lock["package"] if x["name"]==n]
            require(len(ps)==len(ls)==1 and ps[0]["version"]==v and ps[0]["source"].startswith("registry+") and
                    ls[0]["checksum"]==manifest[n]["sha256"], (n, "registry nominal identity"))
        require(not FORBIDDEN.intersection(x["name"] for x in meta["packages"]), "fixture or second core leaked into consumer")
        result = run("cargo", "run", "--locked", "--release", cwd=consumer, env=env, capture=True)
        require("UNIFIED_REGISTRY_TYPE_IDENTITY_OK" in result, "external type proof")
        (evidence/"consumer-output.txt").write_text(result)
        (evidence/"consumer.lock").write_bytes((consumer/"Cargo.lock").read_bytes())
        (evidence/"consumer-tree.txt").write_text(run("cargo", "tree", "--locked", "-e", "normal,build", cwd=consumer, env=env, capture=True))
        (evidence/"duplicates.txt").write_text(run("cargo", "tree", "--locked", "--duplicates", cwd=consumer, env=env, capture=True))
        install = root/"installed"
        run("cargo", "install", "cbvault-cli", "--version", "=0.6.0", "--locked", "--root", str(install), cwd=consumer, env=env)
        binary = install/"bin"/("cbvault.exe" if os.name=="nt" else "cbvault")
        version = run(binary, "--version", cwd=consumer, env=env, capture=True)
        require("0.6.0" in version, ("CLI version", version))
        help_text = run(binary, "--help", cwd=consumer, env=env, capture=True)
        (evidence/"cli-version.txt").write_text(version)
        (evidence/"cli-help.txt").write_text(help_text)
        (evidence/"receipt.json").write_text(json.dumps({"archive_count":len(inventory), "registry_only":True,
             "type_identity":True, "cli_install":True, "cli_version":version.strip(),
             "note":"External nominal type and CLI smoke proof only; full driver/platform, fixture behavior, private downstream and final independent review remain separate gates."},indent=2)+"\n")
    print("UNIFIED_REGISTRY_REHEARSAL_SMOKE_OK")

if __name__ == "__main__":
    main()

