# When do two GROUP BY queries fit together?

[Original comparison](datafusion.md#the-same-query-at-two-revisions) ·
[Protocol](evidence/df-paired/protocol.md) · [Reproduction](../experiments/df-reservations/paired.md) · [Summary](evidence/df-paired/summary.json)

**The same pair of queries could finish or exhaust the same 18 MiB
pool.** The deciding factor in the controlled comparison was whether a
peer still held its reservation when the target needed more room.

## What changed

Two DataFusion sessions used separate current-thread runtimes and one
shared `GreedyMemoryPool`. Each executed a single-partition
Int64 GROUP BY and COUNT over 1,835,008 rows, with 229,376 groups in
4,096-row batches and disk spill disabled. The two inputs differ only
in the order of the final two rows. **N** ends on a new key and **D**
ends on a duplicate. The frequencies and the group counts at every
batch boundary match.

The [observer](../experiments/df-reservations/examples/paired.rs) serialized
changes to the shared pool and recorded separate balances for each owner.
It checked all returned counts, tested that a slice survived dropping its
output batches, and accepted refusals only with a failed pool request and
a root `ResourcesExhausted` error. A reservation peak excludes unsuccessful
requests. The observed successful peak can therefore look identical on
a completed and a refused trial.

## Controlled comparison

The host and pod gave the same controlled results. The table shows
correct target completions **per environment** across three rounds on
each revision. Whenever a peer was present in these controls, it
used N and completed every time.

| Trial | Pool | 55.2.0 N | 55.2.0 D | 3f47099e N | 3f47099e D |
| --- | ---: | ---: | ---: | ---: | ---: |
| Target alone | 9 MiB | 3/3 | 0/3 | 3/3 | 0/3 |
| Peer finishes first | 18 MiB | 3/3 | 3/3 | 3/3 | 3/3 |
| Peer holds its grant | 18 MiB | 3/3 | 0/3 | 3/3 | 0/3 |
| Peer holds its grant | 26 MiB | — | 3/3 | — | 3/3 |

In the held trials, a condition variable paused the peer immediately
after its own balance reached at least 7 MiB. The wait released the
observer lock. The target then ran to completion or refusal. The peer
resumed only after the target returned its grants. The dash means that
case was not scheduled.

| Revision | Actual held bytes | Room left at 18 MiB | N target peak serially at 18 MiB | D target peak serially at 18 MiB |
| --- | ---: | ---: | ---: | ---: |
| DataFusion 55.2.0 | 7,897,088 | 10,977,280 | 7,897,088 | 11,567,104 |
| [Apache 3f47099e](https://github.com/apache/datafusion/commit/3f47099ee7622cd6286b5f02af20e02a31ec5882) | 8,683,640 | 10,190,728 | 8,683,640 | 13,140,088 |

The headroom after the pause lay between the two serial peaks on
each revision. At 26 MiB, the observed combined peaks for N and D were
19,464,192 and 21,823,728 bytes respectively. In these controlled cases
the two demands coincided. This is a retrospective explanation for
the tested inputs. It does not derive peak demand for an unseen plan.

## Two freely competing sessions

In each round the same N and D queries also ran twice without the hold,
once in each thread assignment. A barrier released both after planning.
The observer recorded a positive combined balance with both owners
active in every pair. That shows overlap, without establishing that
the peaks coincided.

| Environment | DataFusion | Both finished | D refused, N finished |
| --- | --- | ---: | ---: |
| Host cgroup | 55.2.0 | 5/6 | 1/6 |
| Host cgroup | 3f47099e | 4/6 | 2/6 |
| K3s pod | 55.2.0 | 5/6 | 1/6 |
| K3s pod | 3f47099e | 5/6 | 1/6 |

A scheduler adding the two isolated peaks would have rejected this
pair at 18 MiB. It would have missed successful runs. Admitting the
pair on the strength of those successes would also be unsafe for a
host promising that both queries will finish. The experiment exposes
the distinction between satisfying a reservation limit and guaranteeing
completion. The data do not establish failure probabilities, fairness,
throughput or a performance ranking between revisions.

## Environment and interpretation

Both builds used Rust 1.97.1 on x86-64 Linux and K3s v1.34.5+k3s1 hosted the pod. The controlled measurements
ran on one machine, first as separate systemd user services and then
inside a single non-root K3s pod. The host and pod used identical
executables. Each applied a one-CPU quota, 768 MiB memory limit and
zero swap. The quota allowed parallel execution within a period. Neither
CPU affinity nor background demand was held constant. The
[release](evidence/df-paired/smoke55.csv) and [upstream](evidence/df-paired/smoke57.csv)
smoke matrices are excluded from all counts.

The first pod was never scheduled because Cilium was not ready. It was
removed. The scheduler placed the next pod after Cilium recovered. No
cluster networking or node settings were changed. The host services
and the pod ran on the same K3s node. They are not independent hardware
replications.

During the first capture of the second release round in the pod,
the client exited with status 143. The [partial record](evidence/df-paired/pod/incomplete/)
contains five cases and lacks final counters. Its cause is unknown.
The three earlier rounds completed normally. We checked pod identity,
process status, binary hashes and memory events, repeated the interrupted
round and completed the remaining two rounds in the same pod. The
tables use only complete rounds. The extra attempt can affect the
pod's cumulative peak.

Every complete trial returned the pool to zero. The six host cgroups
peaked between 65.10 and 68.36 MiB. The pod cgroup recorded a cumulative
peak of 347.85 MiB, including the transfer and storage of both executables.
These peaks cover different lifetimes. They cannot establish a Kubernetes
memory overhead or be attributed to individual queries. No completed
round recorded a memory-limit hit, OOM or OOM kill.

The SQL memory limit controls reservations. It does not cover all inputs,
output buffers or process memory. No Savu pressure guard was installed.
The pool observer synchronizes reservation callbacks and the controlled
pause intentionally changes scheduling. We measured overlapping balances,
without tracing allocation lifetimes or claiming an explanation of the
hash table's internal behavior.

[Host cases](evidence/df-paired/summary.json) · [Pod cases](evidence/df-paired/pod/summary.json) ·
[File hashes](evidence/df-paired/manifest.sha256)
