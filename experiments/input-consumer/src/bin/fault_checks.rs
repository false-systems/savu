//! Preparation only. Restores every mutation before returning or unwinding.
#![forbid(unsafe_code)]
use std::{fs, path::PathBuf, process::Command};
struct Restore {
    path: PathBuf,
    original: String,
}
impl Drop for Restore {
    fn drop(&mut self) {
        fs::write(&self.path, &self.original).expect("restore mutation");
    }
}
fn main() {
    let root = PathBuf::from(std::env::args().nth(1).expect("repository root"));
    let out = root.join("docs/evidence/input-consumer/preparation").join(
        std::env::args()
            .nth(2)
            .expect("new fault-evidence directory name"),
    );
    fs::create_dir(&out).expect("fault evidence directory must be new");
    let cases = [
        (
            "ceiling",
            "policy.rs",
            ".div_ceil(d as u128)",
            ".wrapping_div(d as u128)",
            "exact_ceiling_vectors_and_overflow",
        ),
        (
            "registration",
            "policy.rs",
            "if !g.fits(charge) {",
            "if false {",
            "two_registrations_check_sum_and_refusal_changes_nothing",
        ),
        (
            "sum",
            "policy.rs",
            "if !before.live || !g.fits(total)",
            "if !before.live",
            "separate_peaks_shrink_does_not_create_room_and_unregister_does_not_retire",
        ),
        (
            "race",
            "policy.rs",
            "if !before.live || !g.fits(total)",
            "if !before.live",
            "two_consumers_race_for_one_remaining_grant",
        ),
        (
            "identity",
            "policy.rs",
            "self.role.name()",
            "\"query\"",
            "pool_effect_identity_survives_all_callbacks",
        ),
        (
            "inner-refusal",
            "policy.rs",
            "self.lease.inner.try_grow(r, n)",
            "Ok::<(),DataFusionError>(())",
            "inner_refusal_and_unsupported_growth_preserve_state",
        ),
        (
            "watcher",
            "policy.rs",
            ".any(|w| w.strong_count() != 0)",
            ".any(|_| false)",
            "watched_owner_blocks_retirement_even_without_reservation",
        ),
        (
            "unified-parity",
            "policy.rs",
            "p as u128 * n as u128",
            "p as u128 * (n as u128 + 1)",
            "unified_decisions_match_original_source",
        ),
        (
            "input-rows",
            "lib.rs",
            "self.0.batches.get().iter().map(RecordBatch::num_rows).sum()",
            "0",
            "input_clones_retain_the_session_and_hide_the_owner",
        ),
    ];
    let from_case = std::env::args().nth(3);
    for (name, file, from, to, test) in cases
        .into_iter()
        .skip_while(|c| from_case.as_deref().is_some_and(|name| c.0 != name))
    {
        let path = root.join("experiments/input-consumer/src").join(file);
        let original = fs::read_to_string(&path).unwrap();
        assert!(original.contains(from), "missing mutation {name}");
        let guard = Restore { path, original };
        fs::write(&guard.path, guard.original.replace(from, to)).unwrap();
        let result = Command::new("cargo")
            .current_dir(&root)
            .args([
                "test",
                "--offline",
                "--manifest-path",
                "experiments/input-consumer/Cargo.toml",
                "--lib",
                test,
            ])
            .output()
            .unwrap();
        drop(guard);
        let log = format!(
            "{}\n{}",
            String::from_utf8_lossy(&result.stdout),
            String::from_utf8_lossy(&result.stderr)
        );
        fs::write(out.join(format!("{name}.txt")), &log).unwrap();
        assert!(
            !result.status.success() && log.contains("FAILED") && log.contains(test),
            "fault did not fail its test: {name}"
        );
        println!("{name}: expected test failure, source restored");
    }
    let path = root.join("experiments/input-consumer/src/lib.rs");
    let original = fs::read_to_string(&path).unwrap();
    let guard = Restore { path, original };
    let exposed=guard.original.replace("struct InputOwner {","pub struct InputOwner {")
        .replace("pub struct InputHandle(Arc<InputOwner>);","pub struct InputHandle(pub Arc<InputOwner>);")
        .replace("impl InputHandle {","impl InputHandle {\n pub fn batches(&self) -> &Vec<RecordBatch> { self.0.batches.get() }\n pub fn schema(&self) -> Arc<Schema> { self.0.batches.get()[0].schema() }\n pub fn into_inner(self) -> Vec<RecordBatch> { self.0.batches.get().clone() }");
    fs::write(&guard.path, exposed).unwrap();
    let result = Command::new("cargo")
        .current_dir(&root)
        .args([
            "test",
            "--offline",
            "--manifest-path",
            "experiments/input-consumer/Cargo.toml",
            "--doc",
            "InputHandle",
        ])
        .output()
        .unwrap();
    drop(guard);
    let log = format!(
        "{}\n{}",
        String::from_utf8_lossy(&result.stdout),
        String::from_utf8_lossy(&result.stderr)
    );
    fs::write(out.join("input-api-escape.txt"), &log).unwrap();
    assert!(
        !result.status.success()
            && log.contains("4 failed")
            && log.contains("compiled successfully"),
        "all four escape checks must fail when owners are exposed"
    );
    println!("input API: four expected compile-fail test failures, source restored");
    let restored = Command::new("cargo")
        .current_dir(&root)
        .args([
            "test",
            "--offline",
            "--manifest-path",
            "experiments/input-consumer/Cargo.toml",
        ])
        .output()
        .unwrap();
    fs::write(
        out.join("restored.txt"),
        format!(
            "{}\n{}",
            String::from_utf8_lossy(&restored.stdout),
            String::from_utf8_lossy(&restored.stderr)
        ),
    )
    .unwrap();
    assert!(restored.status.success(), "restored checks failed");
    println!("all restored tests passed");
}
