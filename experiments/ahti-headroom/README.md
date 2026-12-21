# SQL admission during scratch file release

[Findings](../../docs/ahti-headroom-result.md) · [Selective waiting](../ahti-selective/README.md)

## Reproduce

Run from the repository root with Python 3.11+ and sha256sum. This
replay uses archived events only. It needs no running Ahti service.

```sh
d=experiments/ahti-headroom
e=docs/evidence/ahti-headroom
sha256sum --check "$e/manifest.sha256"
python3 -B "$d/test_headroom.py"
python3 -B "$d/headroom.py" | cmp - "$e/report.json"
python3 -B "$d/plot_headroom.py" "$e" | cmp - "$e/headroom.svg"
```

## Input population

Use all accepted stores from four studies with a shared guard, a
961.25 MiB experimental ceiling, 1 MiB allowance and a 224 MiB SQL
permit. Those studies already check FIFO order, writer coverage,
worker actions and health in their own gate tasks. Repeat the checks
for ceiling, budget, shared balance, SQL size, publication, clocks
and final readiness here.

| Archive | Stores | Refills examined | Comparison |
|---|---:|---:|---|
| [Selective](../ahti-selective/README.md) | 2 | 144 | Immediate, fixed, selective |
| [Patience](../ahti-patience/README.md) | 2 | 144 | Immediate, 600 ms, 900 ms |
| [Sizing](../ahti-sizing/README.md) | 3 | 240 | Four combinations of job sizes |
| [Backfill](../ahti-backfill/README.md) | 2 | 96 | Strict and timed |

Exclude backfill's 48 untimed exceptions because they could already
have consumed their attempt before the last two seconds. Use only the
accepted selective stores. Its rejected clock sample is outside the
archive paths. The source studies share a Linux host. The request
sizes, pressure and scheduling policies vary across studies.

## Reconstruct the same stall

Within each four-second refill, look for the first worker yield or
recorded extra attempt immediately after a SQL refusal. The refusal
must start after confirmed publication and within the chosen final
two, three or four seconds of the refill. Require no pending bytes,
at least 64 MiB free, a refusal reply no older than 100 ms and at
least 750 ms to the scheduled cutoff. Ordinary grants cannot start
a stall. An observation can qualify without any extra attempt.

Track the event index of the next successful SQL grant. Require every
qualifying refill to have a first turn for all three windows and the
same next grant for each. A new archive that fails this pairing needs
a separate analysis. Group by initial room measured in bytes. Use
half-open bands beginning at 64, 96, 128 and 160 MiB. Compare the
last driver and allocator readings strictly before the SQL refusal
request at each observation. The report retains the observation ages.

The driver recorded the beginning and return of the worker's truncate
command. Classify a grant as before if its reply precedes the command,
during if the request starts at or after command start and the reply
precedes return, and after if it starts at or after return. Record
ambiguous calls crossing either edge as straddling. A command interval
includes IPC and scheduling time.

## Follow the low-room cases across release

For first observations in the final two seconds with 64 to below
96 MiB available, use the actual guard's zero-pending refusals. The
best deficit is 224 MiB minus the largest availability through the
last refusal before truncation. Separately, add hypothetical byte
increments to the last refusal holding all else fixed. The idle
comparison adds pretrial non-file charge to the earlier file reading
and compares that sum with 736.25 MiB, the working limit less SQL.
Neither calculation grants credit for predicted reclamation.

For a separate check, require a fully charged file at a sample within
25 ms before release, total charge above 736.25 MiB, a zero-pending
refusal within 100 ms and no intervening grant. Find the first driver
reading during truncation strictly before the SQL call where scratch
shmem has partly fallen and total charge is at most 736.25 MiB.
Subtract the recorded pre-refill shmem baseline. Retain the difference
between total charge reduction and shmem reduction. Sampling gaps
can hide a crossing.

Join the SQL grant to its HTTP job by ordinal and verify the dispatch,
response and permit return. Use both driver clock brackets to bound
wall time. Reject offset uncertainty of 1 ms or more. During the
request and before command return, find the first wholly contained
server probe showing an occupied slot. Separately require an occupied
slot with positive DataFusion pool bytes. After each probe take the
first driver reading strictly after its latest possible end if still
inside both intervals. A positive residual indicates scratch charge
above the refill baseline. A probe cannot establish uninterrupted
occupancy between samples.

Each report entry identifies the study, store, one-based trial and
refill. Event indices in the raw trial are zero-based. The values in
`turns` and `grants` are keyed by observation window in seconds.
