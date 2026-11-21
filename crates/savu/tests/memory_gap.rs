//! Explicit Linux diagnostic test binary. The normal gate compiles it but does
//! not silently execute an OOM workload in the gate's own cgroup.
#[path = "../examples/admission_boundary.rs"]
mod probe;

fn main() -> std::process::ExitCode {
    if std::env::args_os().len() == 1 {
        eprintln!(
            "memory_gap: NOT RUN: requires large/bounded/batch ROWS/owned ROWS GROUPS/owned-no-spill ROWS GROUPS and a dedicated \
             zero-swap Linux cgroup matching the explicit limit profile (512 MiB by default); see docs/gap-report.md. \
             The known OOM failure is not a passing safety test."
        );
        return std::process::ExitCode::SUCCESS;
    }
    probe::main()
}
