#!/usr/bin/env python3
"""Test existing conversion source against actual staged archive bytes, without
pretending that mixed upstream locks constitute an accepted release graph."""
import argparse
import hashlib
import importlib.util
import json
import os
from pathlib import Path
import re
import shutil
import tempfile
import tomllib

spec = importlib.util.spec_from_file_location("unified", Path(__file__).with_name("unified-archive-helper.py"))
u = importlib.util.module_from_spec(spec)
spec.loader.exec_module(u)

def main():
    p = argparse.ArgumentParser(description=__doc__)
    p.add_argument("--cbvault", type=Path, required=True)
    p.add_argument("--plybyte", type=Path, required=True)
    p.add_argument("--evidence", type=Path, required=True)
    a = p.parse_args()
    out = a.evidence.resolve()
    out.mkdir(parents=True, exist_ok=False)
    cb = json.loads((a.cbvault/"receipt.json").read_text())
    pb = json.loads((a.plybyte/"report.json").read_text())
    u.require(cb["source"]=="d730ef5563f7206377b0dab7c335e4249f913e22" and cb["registry_only"] and cb["passed"], "CBVault receipt identity")
    u.require(pb["source_revision"]=="8a22b253db59b605acabfb5eb72b439e7c7f2f09" and pb["strict_staged_registry"] and pb["archive_builds"] and not pb["publication"], "PlyByte receipt identity")
    manifest = {**cb["packages"], **{x["name"]: {"source":pb["source_revision"],"version":pb["version"],"sha256":x["sha256"]} for x in pb["packages"]}}
    expected = {**u.VERSIONS, u.GIGA[0]:u.GIGA[1]}
    del expected["scidvault"]
    u.require(set(manifest)==set(expected), "conversion archive inventory")
    paths, entries = {}, {}
    for folder in [a.cbvault/"archives", a.plybyte/"cargo"]:
        for f in sorted(folder.glob("*.crate")):
            name,v=f.name[:-6].rsplit("-",1)
            u.require(expected[name]==v, "version")
            entry,_,_=u.archive_record(f,name,v,manifest[name])
            paths[name,v]=f.resolve()
            entries[u.index_path(name)]=entry
    u.require(set(paths)==set(expected.items()), "missing or excess archive")
    u.require(manifest["gigachess"]["sha256"]==u.GIGA_HASH and manifest["chessdb"]["source"]=="86bdaeb75f037595f6a580a410e8b636ea8bb2b3", "approved foundation identity")
    locks=u.cross_archive_lock_audit(paths,manifest)
    (out/"cross-archive-locks.json").write_text(json.dumps(locks,indent=2)+"\n")
    (out/"archive-manifest.json").write_text(json.dumps(manifest,indent=2)+"\n")
    u.require(locks["passed"], "coordinated archive lock identities fail")
    source=Path(__file__).resolve().parents[1]/"crates/conversion"
    with tempfile.TemporaryDirectory(prefix="plybridge-registry-diagnostic-") as tmp, u.sparse_registry(entries,paths) as url:
        root=Path(tmp)
        consumer=root/"conversion"
        shutil.copytree(source,consumer)
        cargo=consumer/"Cargo.toml"
        s=cargo.read_text()
        s,n=re.subn(r'(?m)^plybyte = \{[^\n]+\}$','plybyte = { version = "=0.3.0", features = ["cbvault"] }',s)
        u.require(n==1,"unexpected source manifest")
        cargo.write_text(s)
        home=root/"cargo-home";home.mkdir()
        (home/"config.toml").write_text('[source.crates-io]\nreplace-with = "staged"\n[source.staged]\nregistry = '+json.dumps(url)+'\n')
        env={**os.environ,"CARGO_HOME":str(home),"CARGO_TARGET_DIR":str(root/"target"),"CARGO_INCREMENTAL":"0","CARGO_BUILD_JOBS":"2"}
        for key in tuple(env):
            if key.startswith("CARGO_REGISTRY") or key.startswith("CARGO_SOURCE"):
                env.pop(key)
        u.run("cargo","generate-lockfile",cwd=consumer,env=env)
        lock=tomllib.loads((consumer/"Cargo.lock").read_text())
        required={"gigachess","chessdb","chessdb-exec","cbvault","cbvault-format","cbvault-chess","plybyte","plybyte-core","plybyte-index","plybyte-native","plybyte-heed3","plybyte-lmdb-sys"}
        for name in sorted(required):
            selected=[r for r in lock["package"] if r["name"]==name]
            want=manifest[name]
            u.require(len(selected)==1 and selected[0]["version"]==want["version"] and selected[0]["checksum"]==want["sha256"] and selected[0]["source"].startswith("registry+"),(name,selected))
        u.require(all(r.get("source","").startswith("registry+") or r["name"]=="plybridge-conversion" for r in lock["package"]), "non-registry dependency")
        (out/"consumer.lock").write_bytes((consumer/"Cargo.lock").read_bytes())
        (out/"consumer-tree.txt").write_text(u.run("cargo","tree","--locked","-e","normal,build",cwd=consumer,env=env,capture=True))
        u.run("cargo","test","--locked","--all-targets",cwd=consumer,env=env)
    receipt={"status":"STRICT_CONVERSION_PROOF_PASS","source":u.run("git","rev-parse","HEAD",cwd=source,capture=True).strip(),"source_test_revision":"3fdd245047e7578f97b9fdf63215ac9cfea4ecf8","registry_only_consumer":True,"conversion_tests":True,"archived_lock_mismatches":len(locks["mismatches"]),"missing_scidvault":True,"strict_conversion_rehearsal":True,"product_release_acceptance":False,"publication":False}
    (out/"receipt.json").write_text(json.dumps(receipt,indent=2)+"\n")
    print(receipt)
if __name__=="__main__":
    main()
