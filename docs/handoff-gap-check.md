# Handoff gap: check against the committed traces

Analysis of evidence present at **f7b7df8**, 2026-11-21. No new query runs or
measurements. No harness, admission, adapter or Lean changes.

**Result:** the completed traces show retained, unreserved post-query memory
at 100,000 and 1,000,000 groups while the collected result is alive. The
1,000-group numeric lower bound is not resolvable with this counter. The
earlier 2.15 MB and 35.08 MB candidates occurred during active aggregation,
well before the final release, not at handoff.

Labels distinguish **Observed** (recorded values), **Read from source**
(harness behavior), **Inferred** (interpretation), and **Unknown**.

## Predictions fixed before inspection

The session request specified at least **16,000 / 1,600,000 / 16,000,000 bytes**
of retained result values for **1,000 / 100,000 / 1,000,000 groups**. Those
thresholds are unchanged here. All three completed repetitions per group count
are included, without averaging.

Two quantities must not be confused: retained result bytes and the process's
net allocator increase from a pre-query baseline. The latter includes changes
to other memory and counter uncertainty. It is what these traces measure.

## 1. Can the traces show handoff?

**Read from source — yes, but not result teardown.**
[`admission_boundary.rs:284–296`](../crates/savu/examples/admission_boundary.rs#L284)
calls `collect` inside `block_on`, storing the entire returned result in
`result`. It then calls `sampler.finish()` before matching `result` and
examining the batches at lines 303–342. Results are **collected whole and
held**, not consumed and dropped batch by batch. The per-group validation
`seen` vector is allocated only after sampling finishes, at line 313.

[`Sampler::start`, gap.rs:69–96](../crates/savu/examples/support/gap.rs#L69)
takes a synchronous baseline, starts a worker, and requests a 5 ms wait between
samples. That is a target cadence, not a maximum interval: reading, printing
and scheduling add time. `finish`/`join`, lines 105–114, sets the stop flag,
unparks the worker and joins it. The worker observes the flag and takes one
last sample labelled **`end`** before returning. On a successful query this
sample is necessarily **after collection and before result validation/drop**.
It is not a sample taken after the process exits. Sampling does **not**
continue until the result is dropped, so there is no result-teardown reading.

**Read from source — what the allocator covers.** The diagnostic binary
installs `CountingAllocator<System>`
([admission_boundary.rs:36–37](../crates/savu/examples/admission_boundary.rs#L36)).
Its reported `in_use` is process-wide Rust allocated-minus-freed bytes, as far
as thread counters have settled; reallocations count their net size change
([allocator.rs:258–275](../crates/savu/src/allocator.rs#L258)). It includes:

- All 16,000,000 input Int64 values: **128,000,000 value bytes**, plus batch,
  array and table metadata. These inputs remain resident throughout the
  sample window. The owned input holder remains in scope at
  [admission_boundary.rs:208–243](../crates/savu/examples/admission_boundary.rs#L208).
- The harness, session/runtime objects, query planning and execution state,
  sampler/logging allocations and collected output—not just the aggregate.
  Session/runtime setup precedes the baseline at
  [lines 249–280](../crates/savu/examples/admission_boundary.rs#L249).
- It is not cgroup charge or allocator-retained free pages. The separate
  `memory.current` reading also covers charges outside live Rust allocations.

**Read from source → inferred — the pool floor.** The input reservation is
`16,000,000 × 8 + 1 MiB = 129,048,576` bytes. Its owner survives collection and
sampling ([lines 211–237](../crates/savu/examples/admission_boundary.rs#L211)).
The pool reading is a **total across consumers**, not the aggregate's own
reservation ([lines 267–278](../crates/savu/examples/admission_boundary.rs#L267)).
Thus the relevant final low value is **129,048,576, not zero**. Equality with
this still-live input reservation implies no additional pool commitment for
the aggregate at that sample, assuming the pool accounting used by the
harness. No total-pool-zero sample is claimed.

**Baseline used:** each run's own first `phase=baseline` allocator reading,
`A0`. Table 1 reports `ΔA = A - A0`, not allocator minus pool and not a
subtraction of unrelated peaks. No baseline is removed from the raw columns.
The original candidate figures were raw `A-P`; their reporter separately
recorded `(A-P) - (A0-P0)`
([memory_gap_report.rs:34–86](../crates/savu/examples/memory_gap_report.rs#L34)).
When `P=P0` at handoff, that adjusted gap equals `ΔA`.

**Unknown:** baseline subtraction does not isolate result allocations. It
removes the initial process level, including resident input, but other live
allocations can change. No result-only allocator counter or matched
after-result-drop baseline was recorded.

## 2. Samples at the final low reservation

**Selection rule:** read every sample in each of the nine successful logs;
find the last sample with pool above its final floor; report the entire
following low-pool suffix, including the forced `end`. This yields 11 samples.
All nine runs also contain three early floor samples (including baseline);
those precede reservation growth and are **not** post-release evidence.

**Observed:** every row below has `P = 129,048,576`. `end` rows have a known
post-collection lifetime from the harness. The two ordinary `sample` rows
are in the final low-pool suffix, but have no explicit collect-complete marker;
their exact placement relative to the return from `collect` is **unknown**.
They are not needed to establish the post-collection observation.

All amounts are bytes. Time is microseconds since sampler start. `line` is
the line in `groups-GROUPS-RUN.log` inside the committed archive. “Above” and
“below” compare the **point estimate** `ΔA` with the unchanged prediction.

| Groups / run | Phase; line; time µs | Pool P | Allocator A | cgroup memory.current | Baseline A0 | Above baseline ΔA | Prediction / point comparison |
|---|---|---:|---:|---:|---:|---:|---|
| 1,000 / 1 | sample; 330; 1,973,029 | 129,048,576 | 128,738,647 | 133,922,816 | 128,657,058 | 81,589 | 16,000 / above, uncertainty unresolved |
| 1,000 / 1 | end; 331; 1,973,124 | 129,048,576 | 128,672,530 | 133,922,816 | 128,657,058 | 15,472 | 16,000 / **below by 528** |
| 1,000 / 2 | end; 339; 1,936,482 | 129,048,576 | 128,672,530 | 134,172,672 | 128,657,058 | 15,472 | 16,000 / **below by 528** |
| 1,000 / 3 | end; 344; 1,968,774 | 129,048,576 | 128,672,530 | 133,976,064 | 128,657,058 | 15,472 | 16,000 / **below by 528** |
| 100,000 / 1 | end; 625; 3,656,796 | 129,048,576 | 130,767,759 | 136,437,760 | 128,657,064 | 2,110,695 | 1,600,000 / above |
| 100,000 / 2 | end; 591; 3,388,983 | 129,048,576 | 130,767,759 | 136,437,760 | 128,657,064 | 2,110,695 | 1,600,000 / above |
| 100,000 / 3 | sample; 581; 3,332,424 | 129,048,576 | 130,767,759 | 136,429,568 | 128,657,064 | 2,110,695 | 1,600,000 / above |
| 100,000 / 3 | end; 582; 3,332,555 | 129,048,576 | 130,767,759 | 136,429,568 | 128,657,064 | 2,110,695 | 1,600,000 / above |
| 1,000,000 / 1 | end; 2544; 15,051,585 | 129,048,576 | 145,447,827 | 156,332,032 | 128,657,067 | 16,790,760 | 16,000,000 / above |
| 1,000,000 / 2 | end; 2546; 15,077,980 | 129,048,576 | 145,447,827 | 156,332,032 | 128,657,067 | 16,790,760 | 16,000,000 / above |
| 1,000,000 / 3 | end; 2483; 14,898,300 | 129,048,576 | 145,447,827 | 156,565,504 | 128,657,067 | 16,790,760 | 16,000,000 / above |

**Observed uncertainty:** every baseline has an allocator error bound of
65,536 bytes; every listed later sample has a bound of 131,072 bytes.
**Inferred conservative bound:** their difference can be off by up to
**196,608 bytes**, without assuming independence or averaging the repeats.
This covers counter unsettledness, not changing background ownership.

- **1,000 groups:** the literal claim that the *reported baseline-subtracted
  end count* must be at least 16,000 is **refuted by all three point readings**.
  They report 15,472, not 16,000; they have not been rounded up or clamped.
  However, the interval `15,472 ± 196,608` includes 16,000, and `ΔA` is not a
  result-only counter. The physical retained-result lower bound is therefore
  **not decidable**, not refuted, from these readings. The extra ordinary
  sample in run 1 does not resolve that uncertainty.
- **100,000 groups:** all three end readings exceed 1,600,000. Even subtracting
  the conservative counter uncertainty leaves **1,914,087** net bytes.
- **1,000,000 groups:** all three exceed 16,000,000. Subtracting the uncertainty
  leaves **16,594,152** net bytes.

**Observed:** the raw end gaps `A-P` are **-376,046 / 1,719,183 / 16,399,251**
bytes for the three configurations respectively, in every repetition.
The low-cardinality negative value does not establish zero unreserved output:
the input reservation contains 1 MiB of allowance as well as its value bytes.

**Inferred:** source-known held results plus the final low pool and the two
larger positive residuals support the handoff gap. The observations do **not**
assign every residual byte to result buffers or measure the exact instruction
at which the aggregate called `try_resize(0)`. The earlier source audit's
256 MB prediction for a completed 16-million-group result remains unobserved.

## 3. Where the earlier candidates occurred

Terminology here: **birth** means the allocation/growth side of accounting,
before newly created state is fully declared; **handoff** means live results
pass to another holder while the producer releases their charge; **teardown**
means destruction of held state or results. The logs use `baseline`, `sample`
and `end`, not these contract labels. Lifecycle classification below is
**inferred** from observed timing/reservations and the harness/source flow.
It is not an allocation-stack trace. In particular, `end` is a held-result
sample, not result teardown.

The maximum is recomputed over all samples and checked against the committed
summary's sample count, exact first maximum record and signed gap. All ties
are included in the counts and first/last timestamps below; a range does not
mean the gap was continuously maximal between those times.

| Groups / run | Earlier maximum A-P | Pool at maximum | First–last maximum time µs | Raw lines, first–last; occurrences | Later pool growth? | Placement / contract moment |
|---|---:|---:|---|---|---|---|
| 1,000 / 1 | -63,051 | 129,162,976 | 131,833–482,432 | 35–93; 58 | No higher pool sample | Active aggregation, before final release; birth-side/processing, exact allocation event unknown |
| 1,000 / 2 | -63,051 | 129,162,976 | 136,679–476,533 | 36–93; 57 | No higher pool sample | Active aggregation, before final release; birth-side/processing, exact allocation event unknown |
| 1,000 / 3 | -14,651 | 129,048,576 | 5,368 | 14; 1 | Yes | Startup before the first observed reservation increase; birth-side, **not handoff despite the low pool** |
| 100,000 / 1 | 2,148,659 | 131,309,568 | 29,026 | 23; 1 | Yes, to 133,446,272 | State-growing/active aggregation; birth-side, not handoff/teardown |
| 100,000 / 2 | 2,148,659 | 131,309,568 | 28,541 | 23; 1 | Yes, to 133,446,272 | State-growing/active aggregation; birth-side, not handoff/teardown |
| 100,000 / 3 | 2,148,659 | 131,309,568 | 23,178–28,355 | 22–23; 2 | Yes, to 133,446,272 | State-growing/active aggregation; birth-side, not handoff/teardown |
| 1,000,000 / 1 | 35,080,422 | 164,241,408 | 633,527–742,377 | 124–142; 19 | Yes, to 179,251,456 | State-growing/active aggregation; birth-side, not handoff/teardown |
| 1,000,000 / 2 | 35,080,422 | 164,241,408 | 642,479–752,488 | 125–143; 19 | Yes, to 179,251,456 | State-growing/active aggregation; birth-side, not handoff/teardown |
| 1,000,000 / 3 | 35,080,422 | 164,241,408 | 641,423–749,003 | 126–144; 19 | Yes, to 179,251,456 | State-growing/active aggregation; birth-side, not handoff/teardown |

**Observed:** the 2.15 MB maxima occur about 23–29 ms after sampler start,
versus final held-result samples at 3.33–3.66 seconds. The 35.08 MB maxima
occur around 0.63–0.75 seconds, versus final samples at 14.90–15.08 seconds.
Both precede later increases in pool reservations. For example,
`groups-1000000-1.log` lines 142–145 show the maximum followed by lower
allocator readings at the old reservation; line 146 then shows the pool
increase. This is not the final low-pool interval.

**Inferred:** those two candidate figures measure the birth/growth side, not
the output handoff gap and not a teardown bound. For the first two 1,000-group
runs the maximum is a negative plateau during active aggregation; the trace
does not establish that group-state capacity was growing at each tied sample.
The previous candidate of zero at this cardinality was a nonnegative clamp
of negative measured gaps, not an observed zero-byte result or proven step.
No candidate in this nine-run table was selected from an `end` sample.

## 4. Smallest follow-up that would resolve the remaining ambiguity

**Description only; not run.** No new run is needed to establish the larger
post-collection observations above. To isolate the result's own lifetime,
one run with **100,000 groups** is enough to test the remaining handoff/drop
question with the current counter scale. It is the smallest *already tested*
cardinality whose 1.6 MB payload clears the recorded uncertainty; this is not
a claim that 100,000 is the mathematical minimum possible group count.

Use the same non-null Int64 key/COUNT query and owned 8,192-row input batches.
Keep the existing total-row, pool and memory-limit settings so this is one
instrumentation change, not a new workload comparison. Collect the whole
result and explicitly hold it until a labelled post-collection sample has
been acknowledged. Keep the input holder, session and runtime alive and
unchanged. Record pool reserved, allocator count **and its uncertainty**, and
`memory.current` at baseline, while holding the completed result, and after
explicitly dropping the result. Continue until an acknowledged post-drop
sample; do not rely on a sleep accidentally overlapping a 5 ms tick.
Record the result's unique backing-buffer bytes as a separate attribution
check. A matched held-versus-dropped difference is missing from today's data.
For a strict 16,000-byte check at 1,000 groups, the counter uncertainty would
first have to be made materially smaller than that amount; repeating the
same uncertain point reading would not decide it.

## Evidence and analysis checks

Inputs are the committed [raw archive](evidence/group-state-raw.tar.gz), its
nine `groups-{1000,100000,1000000}-{1,2,3}.log` members, and
[group-count summaries](evidence/group-count-runs.jsonl). The archive's
SHA-256 is
`3b24be067f28b285d8b444b8b1cfb8b26b3c53b616d8f9b3dadf211b19c96463`;
the working file and `git show f7b7df8:docs/evidence/group-state-raw.tar.gz`
agree. All nine logs end in `outcome=correct` and process exit 0. The damaged
16-million-group trace is not used or repaired.

A read-only Rust helper parses the original JSON records, preserving their
line numbers, and refuses malformed/missing fields or incomplete phases.
It checks each recomputed first maximum and sample count against the existing
summary. Observed sample counts are **320 / 328 / 333**, **609 / 575 / 566**,
and **2,528 / 2,530 / 2,467**, respectively. The helper returned exit 0.
A scratch missing-summary control returned exit **4**, with
`incomplete analysis: missing committed summary`; it produced no invented
numeric output. Committed traces and summaries were untouched.

The helper's only inputs are files; it does not execute a query, read a live
allocator/cgroup, or alter the data. Its source is included below to keep
this a docs-only commit. The analysis output SHA-256 was
`c8453693a2e495e81009e92a3b5a7a8aefea8f153164bdbb4fedb8d622447b5b`.

## What is still unknown

- Exact result-only allocated bytes and how much of `ΔA` comes from changed
  runtime, metadata or logging allocations. Baseline subtraction is not
  ownership attribution.
- Whether the 1,000-group result meets a 16,000-byte allocator lower bound
  in these samples: the point readings fail the numerical comparison, but
  uncertainty and other allocation changes prevent a physical refutation.
- Exact timing of reservation release relative to each component reading.
  [gap.rs:37–46](../crates/savu/examples/support/gap.rs#L37) reads pool,
  allocator and cgroup sequentially, then records the elapsed time.
- The precise allocation responsible for each early maximum. “Birth-side”
  locates the interval; it does not identify a particular resize or buffer.
- Result teardown, input teardown, continuous peaks, cancellation and the
  completed 16-million-group handoff: none is measured by these nine traces.
- A contractual step or background margin. These observations certify neither.

## Reproducing the read-only analysis

Extract only the nine named log members from the committed archive into a
scratch directory. Save the Rust block below as `src/main.rs` of a scratch
Cargo package, with edition 2024, an empty `[workspace]` and the existing
dependency `serde_json = "=1.0.154"`. Run that helper with the extracted
directory and `docs/evidence/group-count-runs.jsonl` as its two arguments.
It prints nine JSON records, including every terminal low-pool sample and
the first/last tied maximum. This executes **analysis of saved files only**,
not the measurement harness. Missing evidence exits 4.

```rust
use serde_json::{Value, json};
use std::{error::Error, fs, path::Path, process::ExitCode};
type Result<T> = std::result::Result<T, Box<dyn Error>>;
fn number(v: &Value, key: &str) -> Result<i64> {
    v[key].as_i64().ok_or_else(|| format!("missing integer {key}").into())
}
fn gap(v: &Value) -> Result<i64> {
    Ok(number(v, "allocator_bytes")? - number(v, "pool_reserved")?)
}
fn analyze(dir: &Path, summaries: &[Value], groups: i64, run: usize) -> Result<Value> {
    let name = format!("groups-{groups}-{run}.log");
    let input = fs::read_to_string(dir.join(&name))?;
    let mut samples = Vec::new();
    let mut config = None;
    let mut outcome = None;
    let mut exit = None;
    let mut ended = false;
    for (line_no, line) in input.lines().enumerate() {
        if !line.starts_with('{') && !line.contains("\"kind\":") { continue; }
        let start = line.find('{').ok_or("JSON marker without object")?;
        let value: Value = serde_json::from_str(&line[start..])?;
        match value["kind"].as_str() {
            Some("batch_configuration") => config = Some(value),
            Some("query_result") => outcome = Some(value),
            Some("process_exit") => exit = Some(value),
            Some("memory_sample") => {
                if value["complete"] != true || ended { return Err("incomplete/out-of-order sample".into()); }
                for key in ["allocator_bytes", "pool_reserved", "memory_current", "elapsed_us", "allocator_error_bound"] {
                    number(&value, key)?;
                }
                match value["phase"].as_str() {
                    Some("baseline") if samples.is_empty() => (),
                    Some("sample") if !samples.is_empty() => (),
                    Some("end") if !samples.is_empty() => ended = true,
                    _ => return Err("invalid sample phase".into()),
                }
                samples.push((line_no + 1, value));
            }
            _ => (),
        }
    }
    let config = config.ok_or("missing configuration")?;
    if number(&config, "distinct_groups")? != groups || number(&config, "rows")? != 16_000_000
        || number(&config, "largest_input_batch_rows")? != 8192 || config["owned_buffers"] != true
        || outcome.ok_or("missing outcome")?["outcome"] != "correct"
        || number(&exit.ok_or("missing exit")?, "code")? != 0 || !ended {
        return Err("configuration/outcome/coverage mismatch".into());
    }
    for pair in samples.windows(2) {
        if number(&pair[0].1, "elapsed_us")? > number(&pair[1].1, "elapsed_us")? {
            return Err("time went backwards".into());
        }
    }
    let baseline = &samples.first().ok_or("no baseline")?.1;
    let end = &samples.last().ok_or("no end")?.1;
    let floor = number(end, "pool_reserved")?;
    if floor != number(baseline, "pool_reserved")? { return Err("final pool differs from baseline".into()); }
    let gaps: Vec<i64> = samples.iter().map(|(_, v)| gap(v)).collect::<Result<_>>()?;
    let maximum = *gaps.iter().max().ok_or("no gap")?;
    let max_indices: Vec<usize> = gaps.iter().enumerate().filter_map(|(i, &g)| (g == maximum).then_some(i)).collect();
    let first_max = *max_indices.first().ok_or("no maximum")?;
    let last_max = *max_indices.last().ok_or("no maximum")?;
    let terminal_start = samples.iter().rposition(|(_, v)| v["pool_reserved"] != floor)
        .ok_or("no elevated pool sample")? + 1;
    let summary = summaries.iter().find(|v| v["file"].as_str().is_some_and(|p| p.ends_with(&name)))
        .ok_or("missing committed summary")?;
    if summary["samples"] != samples.len() || summary["at_max_observed_gap"] != samples[first_max].1
        || number(summary, "max_observed_allocator_minus_pool")? != maximum {
        return Err("raw analysis disagrees with committed summary".into());
    }
    let annotate = |(line, sample): &(usize, Value)| json!({"line":line,"sample":sample});
    Ok(json!({
        "file":name, "groups":groups, "run":run, "samples":samples.len(),
        "baseline":annotate(&samples[0]), "end":annotate(samples.last().unwrap()),
        "delta_allocator":number(end,"allocator_bytes")? - number(baseline,"allocator_bytes")?,
        "delta_uncertainty_bound":number(end,"allocator_error_bound")? + number(baseline,"allocator_error_bound")?,
        "prediction":16*groups, "end_gap":gap(end)?, "max_gap":maximum,
        "first_max":annotate(&samples[first_max]), "last_max":annotate(&samples[last_max]),
        "max_occurrences":max_indices.len(),
        "pool_later_exceeds_max_sample":samples[first_max+1..].iter().any(|(_, v)| v["pool_reserved"].as_i64().unwrap() > samples[first_max].1["pool_reserved"].as_i64().unwrap()),
        "early_floor_samples":samples[..terminal_start].iter().filter(|(_, v)| v["pool_reserved"] == floor).count(),
        "terminal_floor_samples":samples[terminal_start..].iter().map(annotate).collect::<Vec<_>>()
    }))
}
fn main() -> ExitCode {
    let result = (|| -> Result<Vec<Value>> {
        let args: Vec<String> = std::env::args().collect();
        if args.len() != 3 { return Err("usage: handoff-analysis RAW_DIR COMMITTED_SUMMARIES".into()); }
        let summaries = fs::read_to_string(&args[2])?.lines().map(serde_json::from_str)
            .collect::<std::result::Result<Vec<Value>, _>>()?;
        let mut rows = Vec::new();
        for groups in [1000, 100000, 1000000] {
            for run in 1..=3 { rows.push(analyze(Path::new(&args[1]), &summaries, groups, run)?); }
        }
        Ok(rows)
    })();
    match result {
        Ok(rows) => { for row in rows { println!("{row}"); } ExitCode::SUCCESS }
        Err(e) => { eprintln!("incomplete analysis: {e}"); ExitCode::from(4) }
    }
}
```
