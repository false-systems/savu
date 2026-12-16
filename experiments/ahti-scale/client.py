"""Build a timed gRPC client from the same fixture as the local study."""
import os
from pathlib import Path
import shutil
import subprocess
import sys
import tempfile

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE.parent/"ahti-local"))
from build import REV, add

TARGET = HERE/"target"
CACHE = HERE.parent/"ahti-release/target/cargo"


def build(repo):
    TARGET.mkdir(exist_ok=True)
    with tempfile.TemporaryDirectory(dir=TARGET) as tmp:
        src = Path(tmp)
        subprocess.run(["git", "-C", repo, "archive", "-o", src/"host.tar", REV], check=True)
        subprocess.run(["tar", "-xf", "host.tar"], cwd=src, check=True)
        client = src/"ahti-server/src/bin/scale_load.rs"
        client.parent.mkdir(exist_ok=True)
        shutil.copyfile(HERE.parent/"ahti-local/load.rs", client)
        add(client, "step_by(512)", "step_by(1024)")
        add(client, "start + 512", "start + 1024")
        call = "let r = client\n            .append_occurrences"
        add(client, call, "let clock = std::time::Instant::now();\n        " + call)
        add(client, '    }\n    println!("{count}");',
            '        println!("{} {} {}", start, end-start, clock.elapsed().as_micros());\n    }')
        subprocess.run(["cargo", "rustc", "--release", "--offline", "--locked", "-j", "6",
                        "-p", "ahti-server", "--bin", "scale_load", "--", "-C", "lto=off"],
                       cwd=src, env=dict(os.environ, CARGO_TARGET_DIR=str(CACHE)), check=True)
        shutil.copy2(CACHE/"release/scale_load", TARGET/"scale_load")


if __name__ == "__main__":
    build(sys.argv[1])
