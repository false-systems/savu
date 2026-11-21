# Prospective no-spill prediction: result

**Supported in the one preregistered run.** At the independently selected
largest pre-release gap, reservation growth was exactly **31,522,816 bytes**
and H/R was **2.237116**. The counter interval **[2.230879, 2.243353]** lies
entirely inside the predeclared **[2.23, 2.25]** band. The query completed and
its one million output keys and counts passed the existing validation.

This supports one growth-point prediction. It does **not** establish an
all-times ratio, a contractual step, or OOM protection.

**Follow-up:** [two separately authorized repeats](no-spill-repeats.md) also
support the unchanged prediction. This page retains the original run's record;
the follow-up reports all three attempts individually.

## What was fixed before seeing the result

The [prediction](no-spill-prediction.md) and diagnostic setting were committed
and pushed to draft PR #10 as
[`0f14108571cad7424843a4ea1bb2239025bb1d70`](https://github.com/false-systems/savu/commit/0f14108571cad7424843a4ea1bb2239025bb1d70)
before execution. The prediction file is unchanged. Its SHA-256 is
`0e71bcee903cf2c7d6153f3b5086cf482fa077f9544efca14c2c140afbc740c4`.

Exactly **one** diagnostic attempt ran, on 2026-11-21, after the environment
capture at 01:16:51 UTC. No retry or tuning followed. Systemd unit:
`savu-no-spill-0f14108-1`; process exit **0**, outcome **correct**. The service
reported 14.456 seconds; the final sample was at 14,105,927 µs after sampler
start. These are different clocks/windows, not contradictory query timings.

The primary witness was fixed as the first maximum H−R among ordinary samples
before the first recorded pool decrease. Neither predicted R nor ratio was
used to choose it. The trace has 2,359 samples: baseline, 2,357 eligible
ordinary samples, and the forced `end`, which is the first observed decrease.
The primary witness is [stdout.log line 102](evidence/no-spill/stdout.log#L102),
at **587,891 µs**. It is also the full sampled-window maximum of H−R.

## Prediction versus observation

H is allocator minus its baseline: **whole-process net growth, not aggregate
memory alone**. R is total pool minus its baseline, not the raw total pool.
The baseline allocator is 128,657,072; baseline pool is 129,048,576 bytes.
The recorded baseline/witness error bounds are 65,536 and 131,072 bytes,
giving conservative difference uncertainty **U=196,608**. No averaging or
independence is assumed. Sequential readings still have no time-skew bound.

| Quantity at primary witness | Predeclared value / rule | Observed | Verdict |
|---|---|---|---|
| R, bytes | 31,522,816 exactly | **31,522,816** | Exact match |
| H/R | Counter interval wholly inside [2.23, 2.25] | Point **2.237115840**; interval **[2.230878834, 2.243352846]** | Supported under the frozen rule |
| H, whole-process bytes | 70,664,763 used as prior anchor, not a separate exact-byte acceptance test | **70,520,191 ±196,608** | 144,572 below the anchor; no retuning of the ratio band |
| Query outcome | Checked completion | **correct**, exit 0; 1,000,000 distinct output keys, each count 16 | Expected completion observed |

The ratio interval is not centered on a newly fitted value. Its endpoints
are `(70,520,191 ± 196,608) / 31,522,816`. Its lower endpoint is only about
0.000879 above the acceptance band's lower edge; that closeness is retained,
not rounded into a stronger result. Comparing the two runs' H values has a
conservative combined counter uncertainty of 393,216 bytes, so their
144,572-byte difference does not establish a change in true process growth.

At the witness, raw pool=**160,571,392**, raw allocator=**199,177,263**, and
sampled cgroup `memory.current`=**176,283,648** bytes. Thus:

```text
R = 160,571,392 - 129,048,576 = 31,522,816
H = 199,177,263 - 128,657,072 = 70,520,191
H-R = 38,997,375
raw allocator-pool = 38,605,871 (24.0428% of paired raw pool)
```

The unchanged strict reporter accepted every sample and exited **0**. Its
original coverage warning remains: **sampled, sequential readings; transient
peaks may be missed**.

## Rest of the trace

| Sampled quantity | Bytes / observation |
|---|---:|
| Largest total pool reservation | 175,251,456 |
| Largest allocator count | 199,177,263 |
| Largest cgroup memory.current | 209,051,648 |
| Final pool, with resident input still reserved | 129,048,576 |
| Final allocator | 145,447,823 |
| Final H, whole-process net growth while result is held | 16,790,751 |

These are sampled maxima, not continuous peaks. Their maxima need not occur
at the same sample. The systemd stderr footer reports an 836.0 KiB memory
peak, inconsistent with the in-process cgroup samples, as in the preceding
rerun. Its cause remains unverified. It is preserved verbatim and **not** used
in the table; the table uses the existing sampler's `memory.current` readings.

The secondary, prediction-conditioned selection (`R=Rpeak=31,522,816`) has
68 ordinary samples from 310,312 to 707,863 µs. Its largest H is the same
primary witness. This is descriptive corroboration, not the independent test.

The largest H/R anywhere with R>0 is **3.088931**, at stdout line 4,
10,539 µs, with H=1,315,835 and R=425,984. Its counter interval is approximately
[2.627392, 3.550469]. It happens **earlier**, during startup. The largest ratio
after the primary witness is 2.237116, first tied at line 103, 594,050 µs:
no later positive-R sample has a larger ratio. At final output handoff R=0,
so the ratio is undefined, not zero. The result is still held; result teardown
is outside the sampled window.

## Same workload; one runtime setting changed

The native measured build used the original `--features linux`, `-j 1`,
locked dependencies, and debug/test profiles without debug info. An earlier
all-features build in the same session was for validation only, not the
measured executable. Linux 6.8.0-149-generic, aarch64, four vCPUs, Rust 1.97.1.
No concurrent Rust build or diagnostic process was observed before execution.

- Same 16,000,000 rows, non-null Int64 keys, one million groups, and SQL query.
- Same 8,192-row owned batches (1,954 batches, maximum backing buffer 65,536
  bytes), execution batch setting 16,000,000 and one partition.
- Same ownership checks: exact copied values/capacities, disjoint buffers,
  one buffer owner and original array dropped before sampling.
- Same 512 MiB dedicated cgroup, zero swap, 120-second timeout, 448 MiB pool,
  32 MiB guard allowance, 250 ms observation age and sampler.
- New diagnostic-only `owned-no-spill` mode uses the pinned public
  `DiskManagerMode::Disabled` API. The harness checks the actual disk manager
  state and records **`temporary_files_enabled:false`** before sampling
  ([stderr line 5](evidence/no-spill/stderr.log#L5)). Other modes keep their
  default enabled setting. No library admission, adapter or Lean file changed.

The saved physical plan still has a Single grouped aggregate; growth logs
name `SingleHashAggregateStream[0]`. DataFusion was not patched. The measured
binary SHA-256 is
`f1a57c7c53acd31f9551e6fd3eb7b4e97b2780a47bf31fc3d2f0e1654c3c4786`.
The unchanged sampler hash is in [environment.txt](evidence/no-spill/environment.txt).

## What the prediction tests—and what remains unknown

**Observed:** relative reservation at the selected growth point fell by
**3,670,016 bytes** from the previous 35,192,832, exactly the predicted
`4 × 917,504` spill-sorting allowance. Whole-process H stayed near the earlier
anchor within recorded uncertainty. The selected ratio therefore increased
from about 2.008 to about 2.237, as predicted in advance.

**Inferred:** this supports the source explanation in the
[relative-step report](relative-step-check.md#4-what-the-pinned-source-explains):
old and new hash tables coexist while the previous reservation remains in
force; disabling spill removes the 4G allowance from that reservation. Under
the explicitly named capacity assumptions, R becomes `30b+8n` rather than
`33.5b+8n`, with essentially the same container overlap.

**Unknown:** the trace still does not record private capacities, allocation
stacks or resize events. It cannot independently prove that exact instruction
caused the sampled plateau, or isolate the aggregate's share of H. The fixed
band is a preregistered tolerance for this test, not a source-proved bound on
other process growth. One successful prediction does not establish
repeatability, other inputs, concurrency, or a whole-lifetime step. Startup
and held-output observations explicitly prevent an all-times 2.24 claim.

No enforcement design is selected.

## Artifacts and validation

[evidence/no-spill](evidence/no-spill/) contains separate untouched
`stdout.log` / `stderr.log`, their stderr-then-stdout `report-input.log`
concatenation, strict `summary.jsonl`, `prediction-check.json`, exact command,
environment/hashes, native build logs and SHA-256 checksums. Concatenation is
not a chronological merge and does not repair or splice any record.
Two validation logs are gzip-compressed to preserve their exact trailing
blank lines without a documentation whitespace violation; decompression was
checked byte-for-byte against the original captures. Diagnostic stdout and
stderr remain plain, unedited text.

The preregistration commit passed the six-task repository gate and exact-commit
verification for 161 declared inputs in a clean checkout. The setting unit
test passes natively on Linux. An isolated branch-bypass mutation made it
fail (`true` versus expected `false`, exit 101); the restored test passes.
Those validation logs are saved. Native Mac linking retained the previously
reported compact-unwind-size warning, without failing the gate.

The read-only Rust analysis below implements the frozen sample selection and
uses integer comparisons for the acceptance band. Before the new measurement,
it classified the original enabled million-group run as **contradicted** under
the new prediction (R=35,192,832, ratio≈2.008); that control is saved as
`enabled-control.json`. Missing input evidence gives exit **4**, no numeric
output. It is not permissive toward absent telemetry.

For reproduction, save the code below as a scratch Cargo package's
`src/main.rs`, edition 2024, dependency `serde_json="=1.0.154"`, with an empty
`[workspace]`. Run it offline with `stdout.log` as its only argument. The
primary selector/verdict was built and checked against the old trace before
measurement. The later-ratio descriptive field was added afterwards; it does
not affect the frozen selection or verdict. No new release dependency is added.

```rust
use serde_json::{Value, json};
use std::{error::Error, fs, process::ExitCode};
type Result<T> = std::result::Result<T, Box<dyn Error>>;
fn n(v: &Value, k: &str) -> Result<i64> {
    v[k].as_i64().ok_or_else(|| format!("missing integer {k}").into())
}
fn analyze(path: &str) -> Result<Value> {
    let input = fs::read_to_string(path)?;
    let mut samples = Vec::new();
    let mut outcome = None;
    let mut ended = false;
    for (i, line) in input.lines().enumerate() {
        if !line.starts_with('{') { continue; }
        let v: Value = serde_json::from_str(line)?;
        match v["kind"].as_str() {
            Some("query_result") => outcome = v["outcome"].as_str().map(str::to_owned),
            Some("memory_sample") => {
                if v["complete"] != true || ended { return Err("incomplete or after-end sample".into()); }
                match v["phase"].as_str() {
                    Some("baseline") if samples.is_empty() => (),
                    Some("sample") if !samples.is_empty() => (),
                    Some("end") if !samples.is_empty() => ended = true,
                    _ => return Err("invalid sample phase order".into()),
                }
                for k in ["allocator_bytes", "pool_reserved", "allocator_error_bound", "elapsed_us", "memory_current"] { n(&v,k)?; }
                samples.push((i+1,v));
            }
            _ => (),
        }
    }
    let base = &samples.first().ok_or("no baseline")?.1;
    let (a0,p0,e0) = (n(base,"allocator_bytes")?,n(base,"pool_reserved")?,n(base,"allocator_error_bound")?);
    let mut primary = None;
    let mut secondary = None;
    let mut all_gap = None;
    let mut max_ratio = None;
    let mut first_decrease = None;
    let mut previous_r = 0;
    let mut previous_t = 0;
    let mut rpeak = 0;
    let mut eligible = 0;
    let mut secondary_samples = 0;
    let mut secondary_first = None;
    let mut secondary_last = None;
    let mut peaks = (0,0,0);
    let mut primary_gap = i64::MIN;
    let mut secondary_h = i64::MIN;
    let mut largest_gap = i64::MIN;
    let mut largest_ratio = f64::NEG_INFINITY;
    for (line,v) in &samples {
        let a=n(v,"allocator_bytes")?; let p=n(v,"pool_reserved")?;
        let h=a-a0; let r=p-p0; let t=n(v,"elapsed_us")?;
        if t<previous_t || r<0 { return Err("time reversal or negative R".into()); }
        let u=if v["phase"]=="baseline" {0} else {e0+n(v,"allocator_error_bound")?};
        rpeak=rpeak.max(r);
        let point=json!({"line":line,"sample":v,"H":h,"R":r,"Rpeak":rpeak,"U":u,
            "H_minus_R":h-r,"ratio":if r>0 {Some(h as f64/r as f64)} else {None},
            "ratio_low":if r>0 {Some((h-u) as f64/r as f64)} else {None},
            "ratio_high":if r>0 {Some((h+u) as f64/r as f64)} else {None}});
        if r<previous_r && first_decrease.is_none() { first_decrease=Some(point.clone()); }
        if v["phase"]=="sample" && first_decrease.is_none() {
            eligible+=1;
            if h-r>primary_gap {primary_gap=h-r;primary=Some(point.clone());}
        }
        if v["phase"]=="sample" && r==31_522_816 && rpeak==r {
            secondary_samples+=1;
            secondary_first.get_or_insert(t);
            secondary_last=Some(t);
            if h>secondary_h {secondary_h=h;secondary=Some(point.clone());}
        }
        if h-r>largest_gap {largest_gap=h-r;all_gap=Some(point.clone());}
        if r>0 && (h as f64/r as f64)>largest_ratio {
            largest_ratio=h as f64/r as f64;max_ratio=Some(point.clone());
        }
        peaks=(peaks.0.max(p),peaks.1.max(a),peaks.2.max(n(v,"memory_current")?));
        previous_r=r;previous_t=t;
    }
    let mut later_max_ratio: Option<Value> = None;
    if let Some(p)=&primary {
        let primary_time=n(&p["sample"],"elapsed_us")?;
        for (line,v) in &samples {
            let r=n(v,"pool_reserved")?-p0;
            if n(v,"elapsed_us")?<=primary_time || r<=0 {continue;}
            let h=n(v,"allocator_bytes")?-a0;
            let ratio=h as f64/r as f64;
            if later_max_ratio.as_ref().is_none_or(|old|ratio>old["ratio"].as_f64().unwrap()) {
                later_max_ratio=Some(json!({"line":line,"elapsed_us":v["elapsed_us"],"H":h,"R":r,"ratio":ratio}));
            }
        }
    }
    let verdict=if !ended || outcome.as_deref()!=Some("correct") {"incomplete experiment"}
    else if let Some(p)=&primary {
        let (h,r,u)=(n(p,"H")?,n(p,"R")?,n(p,"U")?);
        if r==0 {"undecided: zero R"}
        else if r!=31_522_816 || 100*(h+u)<223*r || 100*(h-u)>225*r {"contradicted at sampled witness"}
        else if 100*(h-u)>=223*r && 100*(h+u)<=225*r {"supported at sampled witness"}
        else {"undecided: counter interval overlaps band edge"}
    } else {"undecided: no eligible sample"};
    Ok(json!({"samples":samples.len(),"outcome":outcome,"ended":ended,"baseline":base,
        "primary":primary,"eligible_samples":eligible,"first_decrease":first_decrease,
        "secondary":secondary,"secondary_samples":secondary_samples,
        "secondary_first_us":secondary_first,"secondary_last_us":secondary_last,
        "full_max_H_minus_R":all_gap,"max_ratio_R_positive":max_ratio,
        "later_max_ratio_R_positive":later_max_ratio,
        "peaks":{"pool":peaks.0,"allocator":peaks.1,"cgroup":peaks.2},"verdict":verdict}))
}
fn main() -> ExitCode {
    let result=std::env::args().nth(1).ok_or_else(|| "expected stdout path".into()).and_then(|p|analyze(&p));
    match result {
        Ok(v)=>{println!("{}",serde_json::to_string_pretty(&v).unwrap());ExitCode::SUCCESS},
        Err(e)=>{eprintln!("incomplete analysis: {e}");ExitCode::from(4)},
    }
}
```
