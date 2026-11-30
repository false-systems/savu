//! Executes the frozen schedule once. Existing attempt directories are a stop.
#![forbid(unsafe_code)]
use std::{
    env,
    fs::{self, File, OpenOptions},
    path::{Path, PathBuf},
    process::{Command, Stdio},
};

fn file(path: PathBuf) -> File {
    OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(path)
        .expect("attempt output already exists or cannot be created")
}
fn main() {
    let root = PathBuf::from(env::args().nth(1).expect("repository root required"));
    let root = root.canonicalize().unwrap();
    env::set_current_dir(&root).unwrap();
    let base = root.join("docs/evidence/experimental-admission");
    let mut schedule = Vec::new();
    for r in 1..=3 {
        schedule.push((
            format!("control-r{r}"),
            vec!["teardown", "count", "1000000"],
            true,
        ));
    }
    for (name, shape, groups, mode) in [
        ("varying-16000000", "varying", "16000000", "complete"),
        ("single-batch", "count", "16000000", "single-batch"),
        ("boundary-1048576", "count", "1048576", "complete"),
        ("boundary-1048577", "count", "1048577", "complete"),
        ("cancel-8000000", "count", "8000000", "cancel"),
    ] {
        for r in 1..=3 {
            schedule.push((
                format!("{name}-r{r}"),
                vec!["--experimental", shape, groups, mode],
                false,
            ));
        }
    }
    for (name, _, _) in &schedule {
        assert!(
            !base.join(name).exists(),
            "attempt already exists: {name}; never retry"
        );
    }
    for (name, args, control) in schedule {
        let dir = base.join(&name);
        fs::create_dir(&dir).unwrap();
        eprintln!("starting {name}");
        let binary = if control {
            "/tmp/savu-flight-1795094497/target/debug/examples/program_probe"
        } else {
            "/tmp/savu-flight-1795094497/target/debug/savu-retained-query"
        };
        let status = Command::new("limactl")
            .args([
                "shell",
                "linux-dev",
                "--",
                "sudo",
                "systemd-run",
                "--quiet",
                "--wait",
                "--pipe",
                "--property=MemoryMax=4294967296",
                "--property=MemorySwapMax=0",
                "--property=RuntimeMaxSec=300",
            ])
            .arg(format!("--unit=savu-retained-stage5-{name}"))
            .arg(binary)
            .args(&args)
            .stdout(Stdio::from(file(dir.join("stdout.log"))))
            .stderr(Stdio::from(file(dir.join("stderr.log"))))
            .status()
            .expect("cannot start scheduled attempt");
        let code = status.code();
        fs::write(
            dir.join("exit-code.txt"),
            format!("{}\n", code.map_or("signal".into(), |n| n.to_string())),
        )
        .unwrap();
        let mut check = Command::new("cargo");
        check.args(["run", "--locked", "--offline", "--manifest-path"]);
        if control {
            check
                .arg("docs/evidence/program-stage1/Cargo.toml")
                .arg("--")
                .arg(&dir)
                .arg("control");
        } else {
            check
                .arg("experiments/retained-query/Cargo.toml")
                .args(["--bin", "check", "--"])
                .arg(dir.join("stdout.log"));
        }
        let checked = check
            .stdout(Stdio::from(file(dir.join("analysis.json"))))
            .stderr(Stdio::from(file(dir.join("analysis-stderr.txt"))))
            .status()
            .unwrap();
        fs::write(
            dir.join("checker-exit.txt"),
            format!("{}\n", checked.code().unwrap_or(4)),
        )
        .unwrap();
        eprintln!(
            "finished {name}: process {code:?}, checker {:?}",
            checked.code()
        );
        if control && (!status.success() || !checked.success()) {
            eprintln!("CONTROL FAILED: stop schedule");
            std::process::exit(4);
        }
        if !control {
            let expected = if args.last() == Some(&"single-batch") {
                2
            } else {
                0
            };
            if code != Some(expected) {
                eprintln!("negative process outcome retained for {name}; no retry");
            }
            let body = fs::read_to_string(dir.join("analysis.json")).unwrap();
            if let Ok(v) = serde_json::from_str::<serde_json::Value>(&body)
                && v["violations"]
                    .as_array()
                    .is_some_and(|a| a.iter().any(|v| v["reason"] == "ledger exceeds limit"))
            {
                eprintln!("CORE AUTHORIZATION VIOLATED: stop schedule");
                std::process::exit(4);
            }
        }
    }
    fs::write(
        base.join("schedule-complete.txt"),
        "18 scheduled attempts finished; see each process and checker verdict\n",
    )
    .unwrap();
    assert!(Path::new("docs/program-log.md").exists());
}
