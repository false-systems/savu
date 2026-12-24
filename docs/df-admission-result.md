# Do waiting queries finish under a shared pool limit?

[Protocol](evidence/df-admission/protocol.md) · [Trial records](evidence/df-admission/raw/) · [Summary](evidence/df-admission/summary.json) · [Reproduction](../experiments/df-admission/README.md)

**At 14 MiB, waiting changed whether both queries finished.** Direct
competition produced one typed reservation refusal per pair. The two
waiting policies completed every pair. The host using Savu's ledger
allowed simultaneous reservations in all six pairs and spent less
time waiting than the conservative queue. Its median pair time was
slightly longer, 4.98 s versus 4.74 s.

## Three cycles on one K3s node

Each row covers six fresh processes with two DataFusion 55.2.0 sessions
per process. Each query ran the same single-partition GROUP BY without
spill. The last two inputs exchange positions between the new-key-last
and duplicate-last variants in the [paired study](df-paired-result.md).
Every successful result passed the per-key count checks.

Both means two correct completions. Overlap means both sessions held
positive reservations simultaneously. Wait is the median of the two
workers' summed policy wait times across all pairs. Elapsed is the
median time from worker launch through result validation among completed
pairs only. A dash means no pair completed.

| MiB | Policy | Both | Overlap | Pairs waiting | Wait (s) | Elapsed (s) | Median sampled cgroup peak (MiB) |
| ---: | --- | ---: | ---: | ---: | ---: | ---: | ---: |
| 14 | Direct | 0/6 | 6/6 | 0/6 | 0.00 | — | 189.4 |
| 14 | Peak | 6/6 | 0/6 | 6/6 | 2.29 | 4.74 | 189.7 |
| 14 | Savu | 6/6 | 6/6 | 6/6 | 1.15 | 4.98 | 181.8 |
| 18 | Direct | 6/6 | 6/6 | 0/6 | 0.00 | 4.71 | 194.8 |
| 18 | Peak | 6/6 | 0/6 | 6/6 | 2.06 | 4.54 | 185.7 |
| 18 | Savu | 6/6 | 6/6 | 2/6 | 0.00 | 4.57 | 186.1 |
| 22 | Direct | 6/6 | 6/6 | 0/6 | 0.00 | 4.74 | 195.1 |
| 22 | Peak | 6/6 | 6/6 | 0/6 | 0.00 | 4.51 | 195.1 |
| 22 | Savu | 6/6 | 6/6 | 0/6 | 0.00 | 4.41 | 182.1 |

At 18 MiB the direct pairs all finished. The earlier pod comparison
recorded five completions in six on this revision. The cohorts differ
in instrumentation, schedules and process lifetimes. We kept them
separate. Two ledger trials at 18 MiB waited for room. There is no
matched counterfactual showing that either pair would have failed.

At 14 MiB only [one ledger pair](evidence/df-admission/raw/14/1-savu.csv)
waited on a request that fit the current budget but left neither query
enough room to reach its peak. In the other five pairs waits arose from
capacity alone. A simpler wait-on-capacity policy remains untested.

At 22 MiB every pair completed without a policy wait. In all 54 trials,
including refusals, both workers returned their reservations. Neither pod recorded
a memory-limit hit, OOM or OOM kill. The [DataFusion counters](evidence/df-admission/raw/df.end)
and [Savu counters](evidence/df-admission/raw/savu.end) are cumulative.

## What the host did

**Direct** starts both sessions after planning and lets the shared
GreedyMemoryPool decide each request. At 14 MiB the new-key-last query
was refused twice and the duplicate-last query four times.

**Peak** uses the earlier isolated peaks of 7,897,088 and 11,567,104
bytes. If their sum exceeds the limit, worker B waits for A to complete
and validate its result before B collects its plan. Both inputs and
plans can already be resident.

**Savu ledger** uses two elastic consumers and the same prior peaks.
On each growth request the [experimental host](../experiments/df-admission/src/main.rs)
tries a reserve step on a copy of the Rust ledger. It commits only if the
request fits and at least one query could still reach its given peak in
the remaining room. Otherwise it waits, releases the lock and retries
on notification. Shrinks return capacity and wake waiters. Independent
workers are necessary for the other query to progress.

The waiting rule belongs to this experiment. The ledger supplies accounting
and admission decisions. The policy assumes the fixture's known peaks.
Each trial checks these estimates during execution. Neither the host
policy nor its correspondence to DataFusion has a formal proof.

## Physical admission and interpretation

The one-byte PressureGuard probe returned an incomplete-hierarchy error
in [the DataFusion pod](evidence/df-admission/raw/df.start) and
[the Savu pod](evidence/df-admission/raw/savu.start). The namespace hid
ancestor limits. A finite container memory.max did not suffice for the
guard to establish available capacity. The logical comparison ran without
a physical guard. Query growth can precede reservation updates.

The same binary ran in two temporary non-root pods on one x86-64 K3s
node. Each had a one-CPU quota, 768 MiB memory limit and swap disabled.
Direct and Peak shared a pod. The ledger ran in the other. The runner
used all six policy orders per cycle, reversed the N/D worker assignment
on even repetitions and ran one pair at a time. Cycle order was fixed.
Memory samples include cached files, inputs and other charges. The
pods had different starting charges. A 10 ms sampler can miss short
spikes. Raw cgroup peaks include executable staging and earlier trials.

These are unoptimized research builds on a shared node with background
activity, including local build checks. The observations cannot establish
a speed ranking, memory savings or a general completion bound. Matching
the simple queue's completion count leaves open whether the extra
coordination justifies its cost.
