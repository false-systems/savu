# High-cardinality measurement rerun

On 2026-11-20 at 20:40 UTC, one newly authorized attempt repeated the damaged
16-million-group configuration. It ended in a **typed cooperative refusal**
(process exit 2), not an OOM kill. The strict reporter exited **0** and accepted
392 samples, including baseline and end. Its coverage warning remains:
sampled, sequential readings can miss transient peaks.

## Same measured program and conditions

Source checkout: `6f2cfb071deb432f71a51fc59a5ad9fdfba9965c`.
The diagnostic binary was rebuilt inside Linux before execution.
Its SHA-256 is identical to the earlier measured binary:
`cd49c67d465afd9ab4d1d20028566245637cd2b00dc0d982e06d3929ed29a2a9`.
The harness and sampler source hashes also match the earlier evidence.
No harness, admission, adapter, dependency or Lean source was changed.

- Linux 6.8.0-149-generic aarch64, four vCPUs, Rust 1.97.1.
- Same 16,000,000 rows and distinct groups; same Int64 schema and GROUP BY query.
- Owned 8,192-row input batches; execution batch setting still 16,000,000.
- 512 MiB cgroup limit, zero swap, 120-second process timeout.
- Same 448 MiB pool, 32 MiB guard allowance, 250 ms observation age, one partition.
- The ownership proof again checks all 1,954 batches, disjoint buffers, exact
  copied values and capacities, one owner, and dropping the original array.
- The copied input reservation remains 129,048,576 bytes.

The test ran in its own systemd unit, `savu-groups-rerun-6f2cfb0-1`.
No concurrent Rust build or diagnostic run was observed in the VM before it ran.

## Capture and provenance

The earlier damaged log remains unchanged, as does its explicit parse-error
summary. This attempt is new evidence, not a reconstruction of that log.

This time stdout and stderr were captured separately. That avoids the original
cross-stream record corruption without changing the measured executable.
All timestamped memory samples and the query outcome are on stdout.
Ownership and batch-configuration records are on stderr. A shell wrapper adds
the actual process exit record after the command returns.

For the existing reporter, `rerun-report-input.log` is the byte concatenation
of stderr followed by stdout. This preserves each stream intact and preserves
sample order. It does **not** claim a chronological ordering between streams.
No damaged record was spliced, repaired or inferred. The reporter was rebuilt
from the same source checkout and run without relaxing validation.

The systemd stderr footer reports a 324.0 KiB memory peak, inconsistent with
the much larger in-process cgroup samples. Its cause is unverified. It is
retained verbatim but is **not** used as the cgroup peak below. The table uses
the existing harness's sampled `memory.current`, just as the original report did.

## New observed result

All byte maxima are sampled, not continuous peaks. The three peaks are
independent maxima. Gap and gap percentage use the same sequential sample.

| Attempt | Outcome | Peak pool bytes | Peak allocator bytes | Peak cgroup memory.current | Largest same-sample gap bytes | Gap / paired pool |
|---|---|---:|---:|---:|---:|---:|
| New rerun 1 | cooperative refusal | 263,462,912 | 269,576,352 | 285,278,208 | 70,207,648 | 35.2150% |

At the gap maximum, elapsed time was 1,693,578 microseconds, pool reserved
199,368,704 bytes, allocator held 269,576,352 bytes, and sampled cgroup charge
was 218,693,632 bytes. The allocator counter uncertainty was 131,072 bytes.
The new gap is 102 bytes below the previous maximum, far inside that uncertainty.
No meaningful change in the gap is established by this difference.

## Effect on the candidate calculation

There are now three valid high-cardinality observations: two original runs
and this later attempt, plus the original damaged attempt whose metrics remain
unknown. There are 12 valid group-count summaries across all configurations
and one historical parse-error record. The observations are not all from the
same measurement session. None of the high-cardinality attempts completed
the query; all recorded outcomes are cooperative refusals.

Across the three valid observations, candidate step stays **70,207,750 bytes**,
or **13.0772%** of candidate limit 536,870,912 bytes. Candidate peak commitment
increases to **263,462,912 bytes**. Their sum is **333,670,662 bytes**, leaving
**203,200,250 bytes** for an unspecified candidate margin M. This is conditional
arithmetic over sampled prefixes, not an admission or physical-memory bound.
It does not include any unknown peak from the damaged attempt.

No concurrency experiment or larger-limit experiment was performed. A step
proportional to commitment remains a conjecture, not a conclusion from this rerun.

## Artifacts

All are committed under [evidence/group-count-rerun](evidence/group-count-rerun/):

- `stdout.log` and `stderr.log`: separate, untouched captured streams.
- `rerun-report-input.log`: documented concatenation used by the strict reporter.
- `summary.jsonl`: accepted summary; the original summary file is unchanged.
- `environment.txt`: environment, rebuilt binary and measured source hashes.
- `native-build.log` and `report-build.log`: native rebuild and reporter invocation.
- `SHA256SUMS`: hashes for both streams, reporter input and summary.

See the [original group-state report](group-state-report.md) for the initial
matrix and its preserved warning, and the [contract report](contract-model-report.md)
for the exact hypotheses and the historical candidate table.
