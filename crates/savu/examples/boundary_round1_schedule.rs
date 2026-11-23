//! One prospective schedule; an existing attempt directory is an error.
#![forbid(unsafe_code)]
use std::{
    env,
    fs::{self, File, OpenOptions},
    path::Path,
    process::{Command, Stdio},
};
fn file(path: impl AsRef<Path>) -> File {
    OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(path)
        .expect("new evidence file")
}
fn main() {
    let root = env::args().nth(1).expect("repository root");
    let root = Path::new(&root).canonicalize().unwrap();
    let mode = env::args().nth(2).expect("--list, --tiny or --run");
    assert!(matches!(mode.as_str(), "--list" | "--tiny" | "--run"));
    let base = root.join("docs/evidence/boundary-round-1");
    let binary = "/tmp/savu-boundary-round1-1795094497/target/debug/examples/boundary_round1";
    let checker = env::current_exe()
        .unwrap()
        .with_file_name("boundary_round1_check");
    let mut schedule = Vec::new();
    if mode == "--tiny" {
        for s in [
            "anchor",
            "s1",
            "s2",
            "s2-declaration",
            "s3",
            "s4",
            "s5",
            "s6",
        ] {
            schedule.push((format!("preflight/tiny-{s}"), s, 19, 0));
        }
    } else {
        for g in [1_000_000, 2_000_000] {
            schedule.push((format!("control-{g}-r1"), "anchor", g, 1));
        }
        for s in ["s1", "s2", "s3", "s4", "s5", "s6"] {
            for g in [1_000_000, 2_000_000] {
                for attempt in 1..=3 {
                    schedule.push((format!("{s}-{g}-r{attempt}"), s, g, attempt));
                }
            }
        }
    }
    if mode == "--list" {
        for (name, s, g, _) in schedule {
            println!("{name}\t{s}\t{g}");
        }
        return;
    }
    for (name, _, _, _) in &schedule {
        assert!(!base.join(name).exists(), "attempt already exists: {name}");
    }
    for (name, shape, groups, _) in schedule {
        let dir = base.join(&name);
        fs::create_dir(&dir).unwrap();
        eprintln!("starting {name}");
        let mut command = Command::new("limactl");
        command.args(["shell", "linux-dev", "--"]);
        if mode != "--tiny" {
            command
                .args([
                    "sudo",
                    "systemd-run",
                    "--quiet",
                    "--wait",
                    "--pipe",
                    "--property=MemoryMax=4294967296",
                    "--property=MemorySwapMax=0",
                    "--property=RuntimeMaxSec=300",
                ])
                .arg(format!("--unit=savu-boundary-r1-{name}"));
        }
        let status = command
            .arg(binary)
            .arg(shape)
            .arg(groups.to_string())
            .arg(if mode == "--tiny" { "tiny" } else { "measure" })
            .stdout(Stdio::from(file(dir.join("stdout.log"))))
            .stderr(Stdio::from(file(dir.join("stderr.log"))))
            .status()
            .expect("start attempt");
        fs::write(
            dir.join("exit-code.txt"),
            format!(
                "{}\n",
                status.code().map_or("signal".into(), |v| v.to_string())
            ),
        )
        .unwrap();
        if mode == "--tiny" {
            if !status.success() {
                eprintln!("TINY CHECK FAILED: stop preparation");
                std::process::exit(4);
            }
            continue;
        }
        let checked = Command::new(&checker)
            .arg(&dir)
            .arg(shape)
            .arg(groups.to_string())
            .stdout(Stdio::from(file(dir.join("analysis.json"))))
            .stderr(Stdio::from(file(dir.join("analysis-stderr.txt"))))
            .status()
            .expect("run frozen checker");
        fs::write(
            dir.join("checker-exit.txt"),
            format!("{}\n", checked.code().unwrap_or(4)),
        )
        .unwrap();
        eprintln!(
            "finished {name}: process {:?}, checker {:?}",
            status.code(),
            checked.code()
        );
        if !checked.success() {
            eprintln!("CONTROL OR EVIDENCE CHECK FAILED: stop schedule");
            std::process::exit(4);
        }
        // A shape contradiction, refusal or kill is retained, never retried.
        // Parse failures stop rather than treating missing evidence as success.
    }
    fs::write(
        base.join(if mode == "--tiny" {
            "preflight/tiny-complete.txt"
        } else {
            "schedule-complete.txt"
        }),
        "All scheduled attempts finished without replacement.\n",
    )
    .unwrap();
}
