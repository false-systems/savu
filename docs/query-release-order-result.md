# Reversing reply release did not reliably move the memory rise

With default glibc the rise came in two steps in **7 of 8 runs with
the large reply released first** and **6 of 8 with the small reply
released first**. Both orders also produced delayed rises. In all 16
runs the final eight small pairs stayed 22.80–23.91 MB above the
original small-query baseline at the median.

![Both release orders show an approximately 23 MB sustained rise under default glibc. With one arena, only one of 16 services stayed elevated through the final window.](evidence/query-release-order/release.svg)

## Timing and persistence

A split required rises of at least 8 MiB from pair 95 to 96 and from
96 to 97. A delayed rise required an absolute first change below
8 MiB and a second increase of at least 16 MiB. Other outcomes met
neither rule. Sustained elevation required both windows (97–104 and
121–128) to reach at least 16 MiB above the baseline (25–32) when
comparing medians. Each row covers four passes.

| Allocator | Worker running large | Dropped first | Split | Delayed | Other | Sustained |
|---|---|---|---:|---:|---:|---:|
| Default | A | Large (A) | 4 | 0 | 0 | 4 |
| Default | A | Small (B) | 3 | 1 | 0 | 4 |
| Default | B | Large (B) | 3 | 1 | 0 | 4 |
| Default | B | Small (A) | 3 | 1 | 0 | 4 |
| One arena | A | Large (A) | 0 | 0 | 4 | 1 |
| One arena | A | Small (B) | 1 | 0 | 3 | 0 |
| One arena | B | Large (B) | 0 | 0 | 4 | 0 |
| One arena | B | Small (A) | 1 | 0 | 3 | 0 |

The [predeclared rule](evidence/query-release-order/plan.md) required
at least three splits in four runs for one order and at most one for
the opposite order, under both assignments. Neither reply size nor
worker identity met that rule with either allocator. Four passes per
combination leave room for occasional effects.

With one arena, the one sustained case came on pass two when A ran
large and released first. The final window was 21.77 MB above baseline.
Every other final window under this setting was within 0.14 MB of
baseline. All 512 default post-probe samples were 22.01–23.91 MB
above baseline.

## A clue from the peak at pair 96

We noticed this **after** scoring the runs. In every default service,
the cgroup reached its highest charge at pair 96. Those peaks fell
into two distinct ranges, even though the services ended with similar
amounts of anonymous memory. The same separation appears in the
previous study's eight mixed default runs. Values below are decimal MB.

| Default glibc | Two-step rises | Delayed rises |
|---|---:|---:|
| Release-order study | 76.01–77.55 (13) | 65.31–65.87 (3) |
| Previous worker study | 75.79–77.93 (6) | 65.96–66.36 (2) |

For a two-step rise, the first increase was 11.30–11.96 MB in this
study. For all three delayed rises, anonymous memory was unchanged
at 96 and rose 21.95–22.64 MB at 97. The peak and post-release samples
cannot tell us when within pair 96 the paths diverged. The
[three-size repeat](query-release-repeat-result.md) sampled memory
while both replies were still held. The cumulative peak ranges had
already separated at all three sizes under default glibc.

## Accounting checks

All 8,192 queries completed. SQL execution overlapped in all 4,096 pairs.
All 32 intermediate charges at pair 96 matched the selected release
order. After both drops the host returned to zero reservations every
time. Tracked live Rust bytes were unchanged from pair 95 through 97.
One run had already moved 96 bytes from baseline before the probe.
No cgroup peak exceeded the logical budget and no OOM kills occurred.
These results do not establish a general physical memory bound.

## How we isolated release order

The [previous study](query-single-worker-result.md) always released
A's reply first. Here each service ran 95 small pairs, one mixed pair
at 96 and 32 more small pairs. Both workers stayed alive. The same
worker received the large query in each matched comparison. Dispatch
and collection always ran A then B. Only the order of the two drops
at pair 96 changed. All other pairs still released A first.

The host recorded **9,437,184 bytes** for both replies together.
After the first drop the remaining reservation was **3,145,728 bytes**
when the large reply went first and **6,291,456 bytes** when the small
one went first. This provides a second check on the logged order. We
sampled anonymous memory from `/proc/self/smaps_rollup` after both
drops. We did not sample memory between them.

We ran the two orders back to back in separate services for each
worker assignment and allocator. A first led on passes one and four,
B first on passes two and three. The 32 services shared a release
build on native x86-64 Linux with glibc 2.44. Each service had its
own zero-swap cgroup with 64 MiB above the rounded 106,393,600 byte
logical budget. Small and large queries had 196,608 and 393,216
groups respectively, with 384 full batches and eight sorted rows per
key. The production ledger and admission rules are unchanged.

[Plan](evidence/query-release-order/plan.md) ·
[Schedule](evidence/query-release-order/predictions.json) ·
[Raw observations](evidence/query-release-order/observations.jsonl) ·
[Checked results](evidence/query-release-order/report.json) ·
[Comparisons](evidence/query-release-order/comparisons.json) ·
[Replay instructions](../experiments/query-predictor-round2/README.md#reversing-the-reply-order)
