# Fixed memory allowances for two DataFusion queries

A local policy experiment on the same GROUP BY workload used in Savu.
This is a test of code from the IOx query engine. It does not measure
an InfluxDB server. No InfluxDB data files, deployment or Savu production
changes are involved.

## What changed when we used the InfluxDB fork?

We ran the same two-slot experiment on the DataFusion 52.5.0 fork
pinned by InfluxDB, with the original IOx per-query pool implementation.
The other build uses DataFusion 55.2.0 and adds two trait compatibility
methods. These are local executions in a standalone host. Neither run
includes a Savu scheduling policy.

| DataFusion build | Isolated N peak | Isolated D peak | Largest slot permitting D at 18 MiB |
| --- | ---: | ---: | ---: |
| IOx fork 52.5.0 | 7,897,152 B | 11,567,168 B | 7,307,200 B |
| 55.2.0 | 7,897,088 B | 11,567,104 B | 7,307,264 B |

The fork used 64 more reservation bytes for each input. A slot size of
7,307,264 bytes let D finish on 55.2.0 and caused a typed refusal on
the fork. Both builds completed at their predicted cutoff and refused
D one byte above it. This result identifies a sensitivity to the build.
The source revisions, features and compilers differ. We have not
attributed the additional bytes to a particular change.

The two schedules comprise 43 and 44 pairs, excluding the two solo
calibrations on the fork. The replay verifies the balances, controlled
outcomes and per-owner peaks for each build. It preserves the outcomes
of freely competing workers without predicting which worker wins.

[Upstream fork build](native.md) · [Calibration](calibration.csv) ·
[Fork results](fork.csv) · [Fork summary](fork-summary.json) ·
[55.2.0 results](results.csv) · [55.2.0 summary](summary.json)

## The question

What happens to capacity set aside for a second query while it is idle?
For a total budget B and two allowances of F bytes, the shared pool
starts with B − 2F. A single query can use F plus that shared pool,
or B − F. This follows from the [central pool construction](https://github.com/influxdata/influxdb/blob/185688a5a813016c0d26ec10abbad2ca770670ed/core/iox_query/src/exec.rs#L208-L231)
and [per-query accounting](https://github.com/influxdata/influxdb/blob/185688a5a813016c0d26ec10abbad2ca770670ed/core/iox_query/src/memory_pool.rs#L118-L247).
The [Core server configuration](https://github.com/influxdata/influxdb/blob/185688a5a813016c0d26ec10abbad2ca770670ed/influxdb3/src/commands/serve.rs#L1098-L1110)
disables the optional per-query pool at the revision studied.

## DataFusion 55.2.0 comparison

Each session aggregates 1,835,008 Int64 keys into 229,376 groups in one
partition with spill disabled. N ends on a new key and D on a duplicate.
Only the final two rows change order. The query checks all group counts.
A refusal requires a failed reservation and a ResourcesExhausted root
error. Every grant and release is checked against the shared balance.
Each row represents one pair. No throughput estimates are warranted.

At 18 MiB, N finished before D started. Increasing both slots' allowances
by one byte took a byte from D's maximum because the other slot kept its
share. D needed 11,567,104 bytes in isolation.

| Each slot (bytes) | Available to D (bytes) | Result |
| ---: | ---: | --- |
| 7,307,263 | 11,567,105 | Completed |
| 7,307,264 | 11,567,104 | Completed |
| 7,307,265 | 11,567,103 | Refused |

With N held at 7,897,088 bytes, D was refused at 14 and 18 MiB for all
tested allowances, including zero. At 22 MiB all tested pairs completed.
There were two unrestricted races per configuration, one per thread
assignment. The recorded outcomes are in [the summary](summary.json).
There are too few runs to estimate refusal probabilities.

The [reservation control](controls.log) shows why a fixed allowance can
be useful. Under 14 MiB a request for 11,567,104 bytes succeeded and
a second request for 4 MiB failed. With 4 MiB per slot the large request
was refused and the small one fit. That control uses reservations alone.

## Reproduce

Read [the plan](plan.md) and [raw observations](results.csv). Replay
the archive with Python 3.10 or later. A new run can have different
race outcomes. The replay checks the controlled predictions explicitly.

```sh
sha256sum --check manifest.sha256
python3 -B check.py results.csv | cmp - summary.json
python3 -B check.py fork.csv --fork | cmp - fork-summary.json
cargo +1.97.1 test --locked
cargo +1.97.1 run --locked > fresh.csv
python3 -B check.py fresh.csv
```

The measured binary was built by rustc 1.97.1 using Savu's cached
DataFusion 55.2.0 and Tokio libraries. The standalone Cargo manifest and
lockfile come from the original paired fixture. The generator and two
shell scripts record the original build paths relative to supplied
InfluxDB and Savu checkouts. They require the same compiled dependency
names. Use the Cargo commands above for other environments. The saved
digest identifies the original executable, which is excluded here.

The port retains IOx's reservation operations, adds the name and Display
methods required by DataFusion 55, and uses the same accounting assertions
as the original upstream unit test. The adapted test checks the typed
refusal and skips the version-dependent text snapshot. See [NOTICE](NOTICE).

A fixed allowance and a policy that waits for releases answer different
questions. A useful next comparison would measure the completion and
waiting time of short queries behind long ones, with unused allowances
either held or loaned. These data do not establish that one policy wins.
