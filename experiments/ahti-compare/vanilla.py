"""Build the unmodified host at the same revision and profile as ahti-local."""
from pathlib import Path
import json
import os
import shutil
import subprocess
import sys
import tempfile
import tomllib

sys.path.insert(0, str(Path(__file__).resolve().parents[1] / "ahti-local"))
from build import REV, TARGET
from run import digest


def build(repo):
    env = dict(os.environ, CARGO_TARGET_DIR=str(TARGET/"target"))
    with tempfile.TemporaryDirectory(dir=TARGET) as tmp:
        src = Path(tmp)
        archive = src/"host.tar"
        subprocess.run(["git", "-C", repo, "archive", "-o", archive, REV], check=True)
        subprocess.run(["tar", "-xf", archive], cwd=src, check=True)
        # Git restores old mtimes. Invalidate the cached instrumented crates.
        for path in ("ahti-query/src/engine.rs", "ahti-server/src/lib.rs", "ahti-server/src/main.rs"):
            (src/path).touch()
        versions = lambda p: sorted((v["name"], v["version"]) for v in tomllib.loads(p.read_text())["package"])
        lock = src/"Cargo.lock"
        original = versions(lock)
        if any(name == "savu" for name, _ in original) or (
                sorted(original+[("savu", "0.1.0")]) != versions(TARGET/"instrumented.lock")):
            raise ValueError("unexpected dependency differences")
        subprocess.run(["cargo", "build", "--locked", "--offline", "-p", "ahti-server",
                        "-j", "8", "--bin", "ahti"], cwd=src, env=env, check=True)
        shutil.copy2(TARGET/"target/debug/ahti", TARGET/"ahti-vanilla")
        hashes = {k:digest(TARGET/k) for k in ("ahti-vanilla", "ahti", "savu_load", "instrumented.lock")}
        if hashes["ahti-vanilla"] == hashes["ahti"]:
            raise ValueError("same binary")
        markers = ("engine::COLLECTING", "engine::SamplingCollection", "::savu_probe",
                   "savu::snapshot::snapshot", "savu_sampler::start")
        for binary in ("ahti-vanilla", "ahti"):
            with tempfile.TemporaryFile() as symbols:
                subprocess.run(["nm", "-C", TARGET/binary], stdout=symbols, check=True)
                symbols.seek(0)
                found = {m for line in symbols if b"savu" in line or b"engine::" in line
                         for m in markers if m.encode() in line}
            if found != (set(markers) if binary == "ahti" else set()):
                raise ValueError(f"unexpected instrumentation in {binary}: {found}")
        print(json.dumps(dict(revision=REV, plain_lock=digest(lock), hashes=hashes,
                              instrumented_only=markers), indent=2))


if __name__ == "__main__":
    build(Path(sys.argv[1]).resolve())
