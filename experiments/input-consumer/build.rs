use std::{env, fs, process::Command};
fn main() {
    println!("cargo:rerun-if-changed=Cargo.lock");
    let lock = fs::read_to_string("Cargo.lock").expect("locked experiment required");
    let versions = [
        ("datafusion", "55.2.0"),
        ("datafusion-execution", "55.2.0"),
        ("datafusion-common", "55.2.0"),
        ("datafusion-physical-plan", "55.2.0"),
        ("arrow-array", "59.3.2"),
        ("arrow-buffer", "59.3.2"),
        ("hashbrown", "0.17.1"),
        ("foldhash", "0.2.0"),
        ("datafusion-common-runtime", "55.3.0"),
    ];
    let rustc = Command::new(env::var("RUSTC").unwrap())
        .arg("--version")
        .output()
        .unwrap();
    let pinned = versions
        .iter()
        .all(|(n, v)| lock.contains(&format!("name = \"{n}\"\nversion = \"{v}\"")))
        && String::from_utf8_lossy(&rustc.stdout).starts_with("rustc 1.97.1 ");
    println!(
        "cargo:rustc-env=PINNED_BUILD={}",
        if pinned { "yes" } else { "no" }
    );
}
