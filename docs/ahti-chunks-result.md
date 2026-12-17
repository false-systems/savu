# When can a smaller allocation overlap SQL?

**Ahti was collecting SQL results during the first 128 MiB allocation
in all four simultaneous starts.** With the same worker arriving one
second later, the two sides took turns in all four runs. A single
384 MiB allocation always waited for all 16 queries to finish.

Both sides finished in every burst. All 256 SQL calls returned the
expected distinct count of 131,072. Neither sampler recorded growth
above the 512 MiB experimental budget. The maximum was 508.9 MiB.
The final store contained one million rows and passed readiness.
There were no SQL errors, kernel memory-limit hits or OOM events.

![SQL requests and worker waits, page touches and holds across sixteen bursts](evidence/ahti-chunks/timeline.svg)

## What changed

We repeated the [shared guard experiment](ahti-coop-result.md) with
two worker arrival times and four repeats per combination. The worker
touched 384 MiB per burst, either all at once or in three successive
128 MiB mappings. Each mapping closed before the next request.
We split one second of nominal hold time across the mappings for both
arrival times. The five-second checkpoint no longer controls release.

| Worker due | Mapping size | Bursts with overlap | Worker permit wait | Both done at | Highest growth | SQL queue p95 |
|---|---|---:|---:|---:|---:|---:|
| Start | 1 × 384 MiB | 0/4 | 6.316 s | 7.73 s | 506.3 MiB | 1.06 s |
| Start | 3 × 128 MiB | 4/4 | 0.009 s | 5.02 s | 338.1 MiB | 1.95 s |
| After 1 s | 1 × 384 MiB | 0/4 | 5.397 s | 7.78 s | 508.9 MiB | 1.16 s |
| After 1 s | 3 × 128 MiB | 0/4 | 0.486 s | 4.89 s | 419.6 MiB | 2.15 s |

Times are medians across four bursts. Worker wait sums the delays for
all grants in a burst. Joint completion runs from burst start through
both sides finishing. With 16 calls, the nearest-rank SQL queue p95
is the longest wait in each burst.

## Where the overlap came from

At startup, SQL received its 224 MiB permit first. The guard reported
288 MiB available on the first refusal of the large request in each
startup burst. Later readings fell as low as zero. A 128 MiB
request fit alongside SQL, bringing outstanding permits to 352 MiB.
Ahti recorded 9, 12, 8 and 11 collection samples inside the first
mapping intervals. Each interval overlapped a SQL request for about
100–113 ms. No second or third chunk overlapped a query.

After a second, Linux was already charging memory above the initial
baseline. Three late chunked workers first saw only 14.8, 47.4 and
10.1 MiB available with a SQL permit outstanding. The other worker arrived
between queries and got a grant immediately. In all four bursts the
worker began mapping after 4–13 queries had finished. The guard never
held permits for both sides at once in those bursts.

**Smaller grants improved joint completion at a cost to SQL latency.**
In all eight matched pairs, the chunked worker finished sooner and
the longest SQL queue wait increased. By five seconds, all eight
chunked workers had finished and SQL had returned 120 of 128 answers.
With one large grant, all 128 answers had returned and none of the
eight workers had finished.

## Limits and next test

Ahti's collector samples establish activity within the worker's
mapping interval. They cannot establish simultaneous CPU instructions
or sustained overlap. The largest gaps were 15.2 ms between driver
readings and 58.5 ms between probe starts. Brief peaks could escape
both. Other CPU activity reached 52% on a monitored set. The host
used a separate 6 GiB kernel limit. This is a fixed workload on one
Linux host with a synthetic worker that can release pages in stages.

An earlier driver exited with status 143 after ten bursts. We kept
[those traces](evidence/ahti-chunks/interrupted.jsonl.gz) separate,
stopped its service and ran the complete schedule on a fresh store.

Next, test whether an explicit SQL turn between chunks reduces the
longest queue wait. Compare immediate retries with giving a waiting
query the first opportunity after each unmap. Measure the effect on
both completion times and check the same growth budget.

[Method and replay](../experiments/ahti-chunks/README.md) ·
[Computed results](evidence/ahti-chunks/report.json) ·
[Compressed trace](evidence/ahti-chunks/trials.jsonl.gz)
