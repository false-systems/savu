"""Insert an admission wakeup and a sampler policy into a disposable Ahti build."""
from pathlib import Path
import json
import os
import shutil
import subprocess
import sys
import tempfile
import tomllib

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE.parent/"ahti-interval"))
from interval_build import DEV, REV, TARGET, digest, instrument, add, PROFILE, EXPECTED, inspect

SERVER = TARGET/"ahti-adaptive"


def adapt(src):
    instrument(src)
    engine = src/"ahti-query/src/engine.rs"
    add(engine, "impl QueryEngine {", """static SAMPLER: std::sync::OnceLock<std::thread::Thread> = std::sync::OnceLock::new();
static ADMISSIONS: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);

impl QueryEngine {
    pub fn register_sampler() {
        SAMPLER.set(std::thread::current()).expect("one sampler per test server");
    }
    pub fn sampler_admissions() -> u64 {
        ADMISSIONS.load(std::sync::atomic::Ordering::Acquire)
    }
""")
    add(engine, "            .try_acquire_owned()\n            .map(Arc::new)", """            .try_acquire_owned()
            .inspect(|_| {
                ADMISSIONS.fetch_add(1, std::sync::atomic::Ordering::Release);
                if let Some(thread) = SAMPLER.get() {
                    thread.unpark();
                }
            })
            .map(Arc::new)""")
    server = src/"ahti-server/src"
    shutil.copyfile(HERE/"policy.rs", server/"savu_policy.rs")
    add(server/"lib.rs", "mod savu_sampler;", "mod savu_sampler;\nmod savu_policy;")
    sampler = server/"savu_sampler.rs"
    add(sampler, "    let path = std::path::PathBuf::from(path);", """
    let mode = std::env::var("SAVU_INTERVAL_MS").unwrap_or_default();
    if !matches!(mode.as_str(), "5" | "10" | "25" | "50" | "adaptive") {
        return Err(std::io::Error::other("unknown sampler policy"));
    }
    let path = std::path::PathBuf::from(path);""")
    add(sampler, "            loop {", """            let adaptive = mode == "adaptive";
            if adaptive { QueryEngine::register_sampler(); }
            let mut wait = crate::savu_policy::next_delay(&mode, false, 0, 1 << 27, 0);
            let mut previous = QueryEngine::sampler_admissions();
            loop {""")
    add(sampler, "                std::thread::sleep(Duration::from_millis(5));", """
                if adaptive {
                    std::thread::park_timeout(Duration::from_millis(wait));
                } else {
                    std::thread::sleep(Duration::from_millis(wait));
                }""")
    add(sampler, "                let begin = ts();", """                let begin = ts();
                let admissions = QueryEngine::sampler_admissions();""")
    add(sampler, "                let row = format!(", """                let active = slots > 0 || collecting > 0 || appends > 0 || admissions != previous;
                let next = crate::savu_policy::next_delay(&mode, active, s.pool.reserved, limit, kernel.current);
                let row = format!(""")
    add(sampler, "{peak},{},{}", "{peak},{},{},{admissions},{wait},{next}")
    add(sampler, "                if file.write_all", """                previous = admissions;
                wait = next;
                if file.write_all""")
    return engine, sampler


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
        engine, sampler = adapt(src)
        shutil.copyfile(DEV/"instrumented.lock", src/"Cargo.lock")
        subprocess.run(["cargo", "rustc", "--release", "--offline", "--locked", "-j", "8",
                        "-p", "ahti-server", "--bin", "ahti", "--", "-C", "strip=none"],
                       cwd=src, env=env, check=True)
        finish(src, out, engine, sampler, profile)


def finish(src, out, engine, sampler, profile):
    binary = TARGET/"cargo/release/ahti"
    markers = inspect(binary)
    if markers != EXPECTED["probes"]:
        raise ValueError(f"instrumentation mismatch: {markers}")
    subprocess.run(["strip", "--strip-all", "-o", SERVER, binary], check=True)
    info = dict(revision=REV, profile=profile, rustc=subprocess.check_output(
        ["rustc", "-V"], cwd=src, text=True).strip(), lock=digest(src/"Cargo.lock"),
        markers=markers, sampler=digest(sampler), engine=digest(engine),
        policy=digest(HERE/"policy.rs"), server=digest(SERVER), client=digest(DEV/"savu_load"))
    with (out/"build.json").open("x") as f:
        print(json.dumps(info, indent=2), file=f)


if __name__ == "__main__":
    build(Path(sys.argv[1]).resolve(), Path(sys.argv[2]))
