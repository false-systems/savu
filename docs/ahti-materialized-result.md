# Returning permits after writing and confirming the charge

**The writer finished 22 of 32 refills by the deadline, up from 4
when it held permits until truncation. One refill crossed the
961.25 MiB ceiling by 112 KiB.** The first high reading came while
the writer still held the grant for that chunk.

We repeated the [same size sweep](ahti-margin-result.md) with one
change to the [cooperative writer](ahti-writer-result.md). After
writing and syncing each 64 MiB chunk, it waited for two matching
charge readings at least 5 ms apart. It then returned that permit
and kept the file. The two cooperative runs used the same Ahti
server, guard, worker and client binaries. The guard code stayed
unchanged.

## File progress and memory

| Measurement | Independent | Hold until truncation | Return after confirmation |
|---|---:|---:|---:|
| Full refills by deadline | 32/32 | 4/32 | **22/32** |
| Bytes written, including late completions | 19,456 MiB | 12,224 MiB | 18,112 MiB |
| Refills with a sampled crossing | 23/32 | 0/32 | **1/32** |
| Peak service charge | 1,273.19 MiB | 750.04 MiB | 961.36 MiB |
| Refills with no new SQL grant | 4/32 | 19/32 | 4/32 |
| Neither queue completed work in the last two seconds | 17/32 | 24/32 | 11/32 |

The new writer synced **18,048 MiB by cutoff**, 92.8% of requested
bytes. One 64 MiB append finished after cutoff. Counting that append,
the writer delivered 5,888 MiB more than the earlier cooperative
policy. It wrote more in 28 matched attempts and the same amount
in the other four. Every target through 576 MiB finished. Completion
fell to 3/4 at 640 MiB, 2/4 at 704 MiB, 1/4 at 768 MiB and 0/4 at
832 MiB.

![File size, peak service charge and completion counts by policy and target](evidence/ahti-materialized/materialized.svg)

## The 112 KiB crossing

In trial 6, the first refill targeted 768 MiB. The crossing occurred
on chunk 11 as the file grew from 640 to 704 MiB. Times below are
measured from the first request of the refill.

| Time | Recorded event |
|---:|---|
| 2,409.744 ms | The driver requested a 64 MiB grant. |
| 2,410.634 ms | A driver sample showed 897.109375 MiB charged, leaving 64.140625 MiB. |
| 2,411.992 ms | The guard granted the request. |
| 2,412.194 ms | The writer started appending. |
| 2,455.515 ms | The append and sync finished. |
| 2,456.910 ms | The first high sample showed 961.359375 MiB. |
| 2,462.825 ms | The driver began returning the permit. |
| 2,519.820 ms | The last high sample was recorded. |

The file grew by 64 MiB while total sampled charge grew by 64.25 MiB.
The last pre-write reading left just 144 KiB beyond the requested
64 MiB. The additional 256 KiB used that margin and left the service
112 KiB over. The guard helper did not record its own successful
admission reading. The driver sample cannot establish exactly what
the guard saw or which allocation produced the extra charge.

Twelve driver readings, nine server probes and both confirmation
readings saw the crossing. No other grant arrived between the grant
for chunk 11 and the last high reading. Returning that particular
permit came too late to cause the first crossing. The confirmation
checks establish consistency with the file length. They do not
reserve space for incidental service growth.

## What happened to the queues?

After the sixth append, SQL and the mapping worker received 19 and
111 additional grants respectively across the 32 refills. With the
old policy neither received another grant in any of the 31 refills
that reached six chunks. Shortening permit lifetime removed that
specific obstacle to admission.

Progress was still uneven. SQL completed nothing in the last two
seconds of 24 refills. Its longest completion gap over a trial was
4.67 seconds, up from 4.33 seconds. Both sides held permits together
again within 242 ms of each truncation. Including drain, the client
verified 613 correct answers and the worker finished 389 mappings.
No queued work remained. The store stayed ready with one million
rows and no kernel limit hits or OOM events.

## What the writer could verify

The guard granted 284 writer requests. The driver returned 282
permits after confirmation. The median time from sync completion
to confirmation was 7.14 ms and the maximum was 164.61 ms. One
append ran past cutoff and one grant arrived too late to use.
Both permits stayed live through truncation.

This file has a synchronous writer, a known length and no competing
intentional shared-memory user in the service. Linux shmem readings
were a consistency check on that contract. A general DataFusion
reservation does not provide equivalent evidence that all future
growth has finished.

Each study ran at a different time. Competing work used an estimated
13.1–88.1% of the busiest monitored CPU set in this run. Driver
sampling gaps reached 36.3 ms and server probe gaps reached 526.8 ms.
Extra confirmation reads also cost time. The observations cannot
establish an unconditional safety bound or a throughput ranking.

## Next comparison

Keep the service ceiling fixed and leave a small explicit allowance
inside it for growth outside the chunk. Vary that allowance and
repeat the same order, measuring both overshoot and lost completions.
A single 112 KiB excess cannot determine a safe allowance.

[Method and replay](../experiments/ahti-materialized/README.md) ·
[Computed comparison](evidence/ahti-materialized/report.json) ·
[Compressed trace](evidence/ahti-materialized/trials.jsonl.gz)
