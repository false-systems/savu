"""Instrument a disposable archive, leaving the Ahti checkout untouched."""
from pathlib import Path
import json
import os
import shutil
import subprocess
import sys
import tempfile
import tomllib

HERE = Path(__file__).resolve().parent
REV = "466d43e554fe025bc9008cddc428d3420beab291"
TARGET = HERE / "target"
SAVU = HERE.parents[1] / "crates/savu"


def add(source, old, new):
    text = source.read_text()
    if text.count(old) != 1:
        raise ValueError(f"unexpected source in {source}")
    source.write_text(text.replace(old, new))


def instrument(src):
    server = src / "ahti-server"
    dep = f'savu = {{ path = {json.dumps(str(SAVU))}, features = ["linux", "jemalloc"] }}'
    add(server/"Cargo.toml", "[dependencies]\n", f"[dependencies]\n{dep}\n")
    add(server/"src/main.rs", "static GLOBAL_ALLOCATOR: tikv_jemallocator::Jemalloc = tikv_jemallocator::Jemalloc;",
        """static GLOBAL_ALLOCATOR: savu::CountingAllocator<tikv_jemallocator::Jemalloc> =
    savu::CountingAllocator::new(tikv_jemallocator::Jemalloc);""")
    add(server/"src/lib.rs", "pub mod metrics;", "pub mod metrics;\nmod savu_sampler;")
    add(server/"src/lib.rs", '        .context("creating QueryEngine")?,\n    );',
        '        .context("creating QueryEngine")?,\n    );\n    savu_sampler::start(&query_engine, &metrics_registry)?;')
    shutil.copyfile(HERE/"sampler.rs", server/"src/savu_sampler.rs")
    shutil.copyfile(HERE/"load.rs", server/"examples/savu_load.rs")
    engine = src/"ahti-query/src/engine.rs"
    add(engine, "impl QueryEngine {", """static COLLECTING: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);

struct SamplingCollection;
impl Drop for SamplingCollection {
    fn drop(&mut self) {
        COLLECTING.fetch_sub(1, std::sync::atomic::Ordering::SeqCst);
    }
}

impl QueryEngine {
    pub fn savu_probe(&self) -> (&Arc<dyn MemoryPool>, usize, usize) {
        (&self.runtime.memory_pool,
         self.config.max_concurrent - self.admission.available_permits(),
         COLLECTING.load(std::sync::atomic::Ordering::SeqCst))
    }
""")
    add(engine, '        let mut stream = Self::execute_on(ctx, query).await?;',
        """        let mut stream = Self::execute_on(ctx, query).await?;
        COLLECTING.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
        let _collecting = SamplingCollection;""")


def build(repo):
    TARGET.mkdir(exist_ok=True)
    env = dict(os.environ, CARGO_TARGET_DIR=str(TARGET/"target"))
    # Extract the pinned Git object without using local edits, config or data.
    with tempfile.TemporaryDirectory(dir=TARGET) as tmp:
        src = Path(tmp)
        archive = src/"host.tar"
        subprocess.run(["git", "-C", repo, "archive", "-o", archive, REV], check=True)
        subprocess.run(["tar", "-xf", archive], cwd=src, check=True)
        instrument(src)
        lock = src/"Cargo.lock"
        versions = lambda: sorted((p["name"], p["version"]) for p in tomllib.loads(lock.read_text())["package"])
        before = versions()
        subprocess.run(["cargo", "metadata", "--offline", "--format-version", "1",
                        "--filter-platform", "x86_64-unknown-linux-gnu"],
                       env=env, cwd=src, stdout=subprocess.DEVNULL, check=True)
        if versions() != sorted(before+[("savu", "0.1.0")]):
            raise ValueError("unexpected dependency changes")
        subprocess.run(["cargo", "build", "--locked", "--offline", "-p", "ahti-server", "-j", "8",
                        "--bin", "ahti", "--example", "savu_load"], cwd=src, env=env, check=True)
        shutil.copyfile(lock, TARGET/"instrumented.lock")
        for path in ["ahti", "examples/savu_load"]:
            shutil.copy2(TARGET/"target/debug"/path, TARGET/Path(path).name)


if __name__ == "__main__":
    build(Path(sys.argv[1]).resolve())
