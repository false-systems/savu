"""Install a configurable sampling delay only in a disposable release archive."""
from pathlib import Path
import json
import os
import shutil
import subprocess
import sys
import tempfile
import tomllib

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE.parent/"ahti-release"))
from release import DEV, REV, TARGET, digest, instrument
from build import add
from study import EXPECTED, PROFILE, inspect

DELAYS = (5, 10, 25, 50, 100)
SERVER = TARGET/"ahti-interval"


def build(repo, out):
    out.mkdir(parents=True, exist_ok=True)
    TARGET.mkdir(exist_ok=True)
    env = dict(os.environ, CARGO_TARGET_DIR=str(TARGET/"cargo"))
    with tempfile.TemporaryDirectory(dir=TARGET) as tmp:
        src = Path(tmp)
        archive = src/"host.tar"
        subprocess.run(["git", "-C", repo, "archive", "-o", archive, REV], check=True)
        subprocess.run(["tar", "-xf", archive], cwd=src, check=True)
        profile = tomllib.loads((src/"Cargo.toml").read_text())["profile"]["release"]
        if profile != PROFILE:
            raise ValueError("unexpected Ahti profile")
        instrument(src)
        sampler = src/"ahti-server/src/savu_sampler.rs"
        add(sampler, "    let path = std::path::PathBuf::from(path);", """
    let delay = std::env::var("SAVU_INTERVAL_MS").ok()
        .and_then(|v| v.parse::<u64>().ok())
        .filter(|ms| matches!(*ms, 5 | 10 | 25 | 50 | 100))
        .ok_or_else(|| std::io::Error::other("invalid sample interval"))?;
    let path = std::path::PathBuf::from(path);""")
        add(sampler, "Duration::from_millis(5)", "Duration::from_millis(delay)")
        shutil.copyfile(DEV/"instrumented.lock", src/"Cargo.lock")
        subprocess.run(["cargo", "rustc", "--release", "--offline", "--locked", "-j", "8",
                        "-p", "ahti-server", "--bin", "ahti", "--", "-C", "strip=none"],
                       cwd=src, env=env, check=True)
        binary = TARGET/"cargo/release/ahti"
        markers = inspect(binary)
        if markers != EXPECTED["probes"]:
            raise ValueError(f"instrumentation mismatch: {markers}")
        subprocess.run(["strip", "--strip-all", "-o", SERVER, binary], check=True)
        info = dict(revision=REV, profile=profile, rustc=subprocess.check_output(
            ["rustc", "-V"], cwd=src, text=True).strip(), lock=digest(src/"Cargo.lock"),
            markers=markers, sampler=digest(sampler), server=digest(SERVER),
            client=digest(DEV/"savu_load"), delays_ms=DELAYS)
        with (out/"build.json").open("x") as f:
            print(json.dumps(info, indent=2), file=f)


if __name__ == "__main__":
    build(Path(sys.argv[1]).resolve(), Path(sys.argv[2]))
