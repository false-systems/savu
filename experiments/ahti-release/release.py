"""Build the three release servers from one pinned, disposable Ahti archive."""
from pathlib import Path
import json
import os
import shutil
import subprocess
import sys
import tempfile
import tomllib

HERE = Path(__file__).resolve().parent
TARGET = HERE/"target"
sys.path.insert(0, str(HERE.parent/"ahti-local"))
from build import REV, TARGET as DEV, instrument
from run import digest

HOSTS = ("plain", "allocator", "probes")


def build(repo):
    TARGET.mkdir(exist_ok=True)
    env = dict(os.environ, CARGO_TARGET_DIR=str(TARGET/"cargo"))
    with tempfile.TemporaryDirectory(dir=TARGET) as tmp:
        src = Path(tmp)
        archive = src/"host.tar"
        subprocess.run(["git", "-C", repo, "archive", "-o", archive, REV], check=True)
        subprocess.run(["tar", "-xf", archive], cwd=src, check=True)
        # Rebuild all host crates even when priming the cache with third-party artifacts.
        for pattern in ("*.rs", "*.proto"):
            for path in src.rglob(pattern):
                path.touch()
        lock = src/"Cargo.lock"
        profile = tomllib.loads((src/"Cargo.toml").read_text())["profile"]["release"]
        metadata = dict(revision=REV, profile=profile, rustc=subprocess.check_output(
            ["rustc", "-V"], cwd=src, text=True).strip(), plain_lock=digest(lock))
        # Restore the original engine and startup code for the allocator-only build.
        files = [src/"ahti-query/src/engine.rs", src/"ahti-server/src/lib.rs"]
        original = [p.read_bytes() for p in files]
        for host in HOSTS:
            if host == "allocator":
                instrument(src)
                probes = [p.read_bytes() for p in files]
                for path, data in zip(files, original, strict=True):
                    path.write_bytes(data)
                shutil.copyfile(DEV/"instrumented.lock", lock)
                metadata["instrumented_lock"] = digest(lock)
            elif host == "probes":
                for path, data in zip(files, probes, strict=True):
                    path.write_bytes(data)
            print("Building", host, flush=True)
            # Delay symbol stripping on the final executable until after inspection.
            subprocess.run(["cargo", "rustc", "--release", "--offline", "--locked", "-j", "8",
                            "-p", "ahti-server", "--bin", "ahti", "--", "-C", "strip=none"],
                           cwd=src, env=env, check=True)
            shutil.copy2(TARGET/"cargo/release/ahti", TARGET/(host+".symbols"))
        (TARGET/"metadata.json").write_text(json.dumps(metadata, indent=2)+"\n")


if __name__ == "__main__":
    build(Path(sys.argv[1]).resolve())
