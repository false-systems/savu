//! The one prospective schedule. Never overwrites or retries an attempt.
#![forbid(unsafe_code)]
use std::{
    env,
    fs::{self, File, OpenOptions},
    path::PathBuf,
    process::{Command, Stdio},
};
fn file(path: PathBuf) -> File {
    OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(path)
        .expect("new evidence file")
}
fn main() {
    let root = PathBuf::from(env::args().nth(1).expect("repository root"))
        .canonicalize()
        .unwrap();
    env::set_current_dir(&root).unwrap();
    let base = root.join("docs/evidence/input-consumer");
    let mut schedule = Vec::new();
    for r in 1..=3 {
        schedule.push((
            format!("control-r{r}"),
            vec!["teardown", "count", "1000000"],
            true,
        ));
    }
    for (name, shape, groups, path, limit) in [
        (
            "varying-4g",
            "varying",
            "16000000",
            "complete",
            "4294967296",
        ),
        (
            "varying-3g",
            "varying",
            "16000000",
            "complete",
            "3221225472",
        ),
        (
            "boundary-1048576",
            "count",
            "1048576",
            "complete",
            "4294967296",
        ),
        (
            "boundary-1048577",
            "count",
            "1048577",
            "complete",
            "4294967296",
        ),
        ("cancel-8000000", "count", "8000000", "cancel", "4294967296"),
    ] {
        for variant in ["unified", "split"] {
            for r in 1..=3 {
                schedule.push((
                    format!("{name}-{variant}-r{r}"),
                    vec!["--experimental", shape, groups, path, variant, limit],
                    false,
                ));
            }
        }
    }
    if env::args().nth(2).as_deref() == Some("--list") {
        for (name, args, control) in &schedule {
            println!("{name}\tcontrol={control}\t{}", args.join(" "));
        }
        return;
    }
    for (name, _, _) in &schedule {
        assert!(!base.join(name).exists(), "attempt already exists: {name}");
    }
    for (name, args, control) in schedule {
        let dir = base.join(&name);
        fs::create_dir(&dir).unwrap();
        eprintln!("starting {name}");
        let binary = if control {
            "/tmp/savu-flight-1795094497/target/debug/examples/program_probe"
        } else {
            "/tmp/savu-flight-1795094497/target/debug/savu-input-consumer"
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
            .arg(format!("--unit=savu-input-stage6-{name}"))
            .arg(binary)
            .args(&args)
            .stdout(Stdio::from(file(dir.join("stdout.log"))))
            .stderr(Stdio::from(file(dir.join("stderr.log"))))
            .status()
            .expect("start scheduled attempt");
        let code = status.code();
        fs::write(
            dir.join("exit-code.txt"),
            format!("{}\n", code.map_or("signal".into(), |n| n.to_string())),
        )
        .unwrap();
        let mut checker = Command::new("cargo");
        checker.args(["run", "--locked", "--offline", "--manifest-path"]);
        if control {
            checker
                .arg("docs/evidence/program-stage1/Cargo.toml")
                .arg("--")
                .arg(&dir)
                .arg("control");
        } else {
            checker
                .arg("experiments/input-consumer/Cargo.toml")
                .args(["--bin", "check", "--"])
                .arg(dir.join("stdout.log"));
        }
        let checked = checker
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
            eprintln!("CONTROL FAILED; stop stage");
            std::process::exit(4);
        }
        if !control {
            let body = fs::read_to_string(dir.join("analysis.json")).unwrap();
            if let Ok(v) = serde_json::from_str::<serde_json::Value>(&body)
                && v["violations"]
                    .as_array()
                    .is_some_and(|a| a.iter().any(|v| v["reason"] == "ledger exceeds limit"))
            {
                eprintln!("AUTHORIZATION FAILED; stop stage");
                std::process::exit(4);
            }
        }
    }
    fs::write(
        base.join("schedule-complete.txt"),
        "33 scheduled attempts finished; no retries; see individual verdicts\n",
    )
    .unwrap();
}
