//! Sequential frozen schedule. Never opens an existing attempt directory.
#![forbid(unsafe_code)]
#[path = "support/boundary_round2_case.rs"]
mod fixture;
use fixture::{CASES, SIZES};
use std::{
    error::Error,
    fs::{self, File, OpenOptions},
    path::Path,
    process::{Command, ExitStatus, Stdio},
};

type Result<T> = std::result::Result<T, Box<dyn Error>>;
const NATIVE: &str = "/tmp/savu-boundary-round-2-native/target/debug/examples";

fn fresh(path: impl AsRef<Path>) -> std::io::Result<File> {
    OpenOptions::new().write(true).create_new(true).open(path)
}

fn exit_file(path: impl AsRef<Path>, status: ExitStatus) -> std::io::Result<()> {
    fs::write(
        path,
        format!(
            "{}\n",
            status
                .code()
                .map_or_else(|| "signal".into(), |n| n.to_string())
        ),
    )
}

fn run() -> Result<()> {
    let args: Vec<_> = std::env::args().skip(1).collect();
    let [root, mode] = args.as_slice() else {
        return Err("usage: boundary_round2_schedule ROOT --list|--run".into());
    };
    let mut schedule = vec![
        ("control-1000000".into(), "anchor", 1_000_000),
        ("control-2000000".into(), "anchor", 2_000_000),
    ];
    for case in CASES {
        for n in SIZES {
            for rep in 1..=3 {
                schedule.push((format!("{case}-{n}-r{rep}"), case, n));
            }
        }
    }
    if mode == "--list" {
        for (name, case, n) in schedule {
            println!("{name}\t{case}\t{n}");
        }
        return Ok(());
    }
    if mode != "--run" {
        return Err("invalid schedule option".into());
    }
    let base = Path::new(root)
        .canonicalize()?
        .join("docs/evidence/boundary-round-2");
    for (name, _, _) in &schedule {
        if base.join(name).exists() {
            return Err(format!("attempt already exists: {name}").into());
        }
    }
    let exe = std::env::current_exe()?;
    for (name, case, n) in schedule {
        let dir = base.join(&name);
        fs::create_dir(&dir)?;
        eprintln!("starting {name}");
        let control = case == "anchor";
        let executable = if control {
            "boundary_round1"
        } else {
            "boundary_round2"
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
            .arg(format!("--unit=savu-r2-{name}"))
            .arg(format!("{NATIVE}/{executable}"))
            .arg(case)
            .arg(n.to_string())
            .arg("measure")
            .stdout(Stdio::from(fresh(dir.join("stdout.log"))?))
            .stderr(Stdio::from(fresh(dir.join("stderr.log"))?))
            .status()?;
        exit_file(dir.join("exit-code.txt"), status)?;
        let checker = if control {
            "boundary_round1_check_v2"
        } else {
            "boundary_round2_check"
        };
        let checked = Command::new(exe.with_file_name(checker))
            .arg(&dir)
            .arg(case)
            .arg(n.to_string())
            .stdout(Stdio::from(fresh(dir.join("analysis.json"))?))
            .stderr(Stdio::from(fresh(dir.join("analysis-stderr.txt"))?))
            .status()?;
        exit_file(dir.join("checker-exit.txt"), checked)?;
        eprintln!(
            "finished {name}: process {:?}, checker {:?}",
            status.code(),
            checked.code()
        );
        if !checked.success() || (control && !status.success()) {
            return Err(format!("control or evidence check failed: {name}").into());
        }
    }
    use std::io::Write;
    writeln!(
        fresh(base.join("schedule-complete.txt"))?,
        "32 scheduled attempts finished without replacement."
    )?;
    Ok(())
}

fn main() -> std::process::ExitCode {
    match run() {
        Ok(()) => std::process::ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("round 2 stopped: {error}");
            std::process::ExitCode::from(4)
        }
    }
}
