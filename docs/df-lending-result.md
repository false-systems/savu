# When can a host lend a protected memory reservation?

[Research index](research.md) · [Replay and build](../experiments/df-lending/README.md) · [Lean model](../spec/Savu/Lending.lean)

**The simplest policy that kept every promise here was a queue that
checked each increase.** It let both queries finish on all 57 schedules
without cancellation. Lending let the borrower proceed without waiting
for the protected query to finish on 27 of the 48 schedules where both
policies completed the pair. Lending also missed nine promises. The
experiment gives no reason to prefer lending on completion count.

## The contract

A host has 128 MiB of logical capacity. A holds 4 MiB and has the right
to increase its total to 32 MiB. B asks for 110 MiB. They fit now, but
if A exercises its right, the host needs 14 MiB back. The host sets
a 250 ms deadline from the recall signal to the admission decision.

With capacity C, other charges O, protected floor F and borrower balance B,
the least net return needed is

```text
required = max(0, O + F + B - C)
```

Assume O + F fits and O stays fixed. If the smallest possible timely
return is G, the promise holds for every allowed return exactly when
G covers that shortfall. With no assured return, the host has to keep
the floor available. The [proof](verification.md#lending-and-recall)
is about balances. A ledger decision cannot make B respond.

## Two comparisons

Each table gives 60 trials per policy on local K3s. Each CPU quota
(1, 2 and 4) contributed 20. Quotas do not pin cores. Each build used
three fresh pods on one node. The same 14 cases ran at each quota.
The two producer cases ran four times each. These counts describe the
chosen schedule, including deliberate failures. They are unsuitable
for estimating production failure rates or ranking throughput.

### First run

[Protocol](evidence/df-lending/protocol.md) · [Summary](evidence/df-lending/summary.json) · [Raw records](evidence/df-lending/raw/)

| Host | A completed | B completed | Both completed | B retried after A |
| --- | ---: | ---: | ---: | ---: |
| Direct greedy pool | 6 | 57 | 3 | 0 |
| IOx with two 32 MiB slots | 60 | 3 | 3 | 0 |
| Queue on initial forecast | 48 | 57 | 45 | 42 |
| Savu with conditional lending | 51 | 57 | 48 | 18 |

Direct sharing left A short of room on 54 trials. Fixed slots protected
A and left B at most 96 MiB without the producer. B's 110 MiB request
therefore failed even while A held only 4 MiB. The 88 MiB control
succeeded in all four hosts. This uses the [IOx port](evidence/iox-pool/README.md)
on DataFusion 55.2.0. No InfluxDB server was involved.

The forecast queue missed A on Under25, Under50, Under100 and UnderWeak
at every quota. A 10% underestimate still triggered deferral. At 25%,
the initial 82.5 MiB fit next to the floor. The queue let B grow to
110 MiB without revisiting A's future need. This observation motivated
a second comparison.

### Follow-up with a stronger queue

[Follow-up protocol](evidence/df-lending/control.md) · [Summary and matched cases](evidence/df-lending/checked.json) · [Raw records](evidence/df-lending/checked/) · [Source difference](../experiments/df-lending/checked.patch)

| Host | A completed | B completed | Both completed | B retried after A |
| --- | ---: | ---: | ---: | ---: |
| Direct greedy pool | 6 | 57 | 3 | 0 |
| IOx with two 32 MiB slots | 60 | 3 | 3 | 0 |
| Queue checking each increase | 60 | 57 | 57 | 54 |
| Savu with conditional lending | 51 | 57 | 48 | 18 |

The stricter queue always reserved room for A. It rolled back provisional
grants when B grew too large. For retried work, B's time from trial start
to retry ranged from 16,102 to 37,069 µs with this queue and 17,148 to
39,876 µs with lending. The subsets differ. In the 27 common successes
where only the queue retried, B could start SQL alongside A under
lending. The host did not measure simultaneous execution or isolate
the cost of recall. The other nine differences in retries were cases
where lending failed A.

In both runs the cancellation control stopped B before SQL once per
quota for direct sharing, the queue and Savu. IOx had already refused B
in that case. No cancellation counts as a completed pair.

## How lending failed

The [host](../experiments/df-lending/src/main.rs) previews the ledger
cut on a copy. B owns 32 MiB of disposable scratch. It drops chunks,
shrinks its reservation and sends an acknowledgement. The host checks
the balance again before attempting A's increase. An accurate refusal
can still mean a broken promise.

| Case | What happened in each run |
| --- | --- |
| Exact | B returned 14 MiB in time. A reached 32 MiB at all three quotas. |
| Partial | B returned 13 MiB. A fell short by 1 MiB three times. |
| Late | B waited 300 ms. The host credited zero at the deadline and recorded three timeouts. |
| Extra | An intervening 1 MiB charge consumed the margin after B returned 14 MiB. A fell short three times. |
| Nonreturnable and UnderWeak | With no assured return the host deferred B. UnderWeak first rolled back 82.5 MiB. |
| Pressure and PressurePaid | An 8 MiB producer raised the required return to 22 MiB. With 14 MiB promised the host deferred B. With 22 MiB it recalled that amount. Each case completed 12 pairs. |

## Scope of the observation

The targets are scripted host grants. A and B run single-partition Int64
GROUP BY queries with spilling disabled in child pools. A uses 8,192
rows and 256 groups, B uses 262,144 rows and 32,768 groups. The host
checks every output group and final reservation balance. The borrower
can discard host scratch before SQL starts. We have no corresponding
bound for live hash tables, spill latency or cancellation during SQL.

The producer repeatedly rewrites an 8 MiB ring. That models a fixed
competing charge. It leaves sustained ingestion and changing unmanaged
demand open. All six 768 MiB pod cgroups had swap disabled and recorded
zero limit hits, OOM events and OOM kills. Inputs, allocator retention
and other untracked memory can affect the cgroup samples. Returning a
reservation establishes no physical memory recovery deadline.

For a host that must honour A, use the stricter queue as the baseline.
The next experiment needs a borrower with a measured return mechanism
during execution and a reason to value earlier starts, such as a
predeclared latency target. See the [open questions](roadmap.md#can-an-idle-query-lend-its-allowance).
