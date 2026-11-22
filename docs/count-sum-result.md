# COUNT plus SUM: prospective prediction results

**All three COUNT controls and all twelve COUNT+SUM attempts completed with
correct results and supported the frozen primary predictions.** Each size
has three individual tables below. No retries, tuning, refusals, kills or
timeouts occurred. No prediction was contradicted, so no post-mortem or
revised derivation was needed.

The predicted query-window and full-process reservation peaks also matched
exactly in every attempt. Each held-result H interval cleared its predicted
minimum. No later recorded sample had a larger H−R than its primary witness.
These are sampled observations, not guarantees about events between samples.

For the new shape, the hypothetical charge exceeded sampled peak H by
36.542276% in each 1M attempt, 36.691923% in each 2M attempt, 36.804512% in
each 8M attempt and 36.823304% in each 16M attempt. These are repeated
individual results, not averages. At 16M, the charge was
`65,436,057,600 / 38 = 1,722,001,515.789474` bytes against peak H of
1,258,558,637 bytes. The 463,442,878.789474-byte excess is recorded, not reduced.

The new residual X was 201,869 bytes in each 1M attempt, 201,884 in each
2M and 8M attempt, and 201,885 in each 16M attempt. Their respective
counter intervals were [5,261, 398,477], [5,276, 398,492] and
[5,277, 398,493]. All fit wholly inside the preregistered tolerance. All
post-hoc X-minus-200,000 intervals include zero: no physical residual shift
is resolved by these counters.

## Frozen evidence and scope

The [derivation](count-sum-derivation.md) and [predictions](count-sum-prediction.md)
were committed together and pushed before the measured series, at
**cf06a1d96e637a37468e0d209469aaf50a8abbd5**. They remain unchanged.

| Frozen artifact | SHA-256 |
|---|---|
| Source derivation | `4619091fc45731d4fa864ef13f940c62540c4c779f08db897067be8c55c3551c` |
| Predictions | `929c7a48e9ef29025fb9af645963e5fe74965a809c021e49383575f2d683615f` |
| Acceptance checker | `1f4d96e0943df87f1267008e2cbad068d87f471ad66f52f9cc75c2052b3071a4` |
| Native measured executable | `ce84077806e3a598b3edf0ca9e973fa7892cdd1c55ba2bedd7a9758b91430d94` |

Both document hashes identify that same preregistration commit; there were
not two different preregistrations. Exactly one tiny, unsampled correctness
check preceded it: 32 rows and seven groups. No predicted-size COUNT+SUM
execution preceded the push. Source archive checks, native build logs and
environment records are under [evidence/count-sum](evidence/count-sum/).

All measured attempts used Linux aarch64, DataFusion 55.2.0, Arrow 59.3.2,
hashbrown 0.17.1 and Rust 1.97.1. Every attempt used 16,000,000 total rows,
owned 8,192-row batches, one partition, temporary files disabled, execution
batch target 16,000,000, a 4 GiB cgroup, a 3 GiB pool, a 64 MiB guard margin,
250 ms maximum observation age, zero swap and a 300-second timeout.
Per-run preflight logs checked the same executable hash and available memory.
The original input buffer was dropped; each run records its ownership proof.

The recorded large plans have one `AggregateExec: mode=Single`, one input
partition containing 1,954 batches, and the consumer
`SingleHashAggregateStream[0]`. COUNT+SUM lists COUNT then SUM. Both the new
shape and the controls have an outer `ProjectionExec`; the new shape changes
its output expressions/names and adds SUM, not an extra aggregate stream.
This clarifies the frozen derivation's wording about a naming projection:
it is present in the COUNT control too. Column projections share value buffers
rather than copying them [derivation S12].

## Reading the individual tables

**H is whole-process allocator growth, not aggregate-only memory.** It is
the allocator reading minus that run's baseline. R is pool reservation minus
its baseline. The primary witness is the first maximum H−R among ordinary
samples before the first recorded pool decrease. Selection does not inspect
the predicted R. Baseline and forced end samples are ineligible witnesses.

For COUNT+SUM, the source-derived predictions are `R=38b+65536` and named
containers `=75b+65552`. X is H minus those containers. The only reused
numerical tolerance is **[0, 857782] bytes**, an empirical envelope, not a
source guarantee. Acceptance requires exact R and the entire X counter
interval inside that envelope. Intervals add the recorded baseline and
witness error bounds. The derivation links every source premise and labels
capacity and observability assumptions.

The sampled pool peak covers the query window. The diagnostic full-process
pool peak also covers input construction, which briefly reserves original
input and copies together. That explains the larger full-process peak at
1M and 2M groups. Allocator and cgroup maxima below are **sampled peaks**,
not continuous or necessarily simultaneous maxima.

The secondary cost comparison uses the user-confirmed interpretation:
`(75/38) * peak R` versus peak H, both baseline-subtracted. The tolerance is
not included in the factor. Fractional bytes are the exact arithmetic of
this hypothetical comparison, not an implemented rounded charge. Excess
percent divides charge minus peak H by peak H. H still includes all process
growth. No enforcement design is selected, and no cost is tuned away.

The comparison to the earlier approximate 200,000-byte residual is strictly
post hoc and descriptive. It does not enter acceptance. A difference whose
interval includes zero does not establish a physical change.

Each table describes one scheduled attempt. No averages or replacement
attempts are used. Raw stdout, stderr, strict summaries and fixed-checker
output are preserved separately for every attempt.

## control: 1000000 groups, attempt 1

[Raw stdout](evidence/count-sum/control-r1/stdout.log) · [plan/stderr](evidence/count-sum/control-r1/stderr.log) · [analysis](evidence/count-sum/control-r1/analysis.json).

| Check | Observed / comparison |
|---|---|
| Outcome / exit / samples | correct / 0 / 2462 |
| Primary stdout line / elapsed µs | 103 / 614571 |
| R / predicted R | 31522816 / 31522816 |
| H / predicted containers | 70520217 / 70320144 |
| X / counter interval / primary verdict | 200073 / [3465, 396681] / **supported** |
| Measured H/R | 2.237117 |
| Sampled pool peak / prediction / verdict | 175251456 / 175251456 / supported |
| Full-process pool peak / prediction / verdict | 258097152 / 258097152 / supported |
| Sampled allocator peak / cgroup peak | 199178760 / 208519168 |
| Held-result end: line / R / H | 2462 / 0 / 16790777 |
| End H interval / minimum / verdict | [16594169, 16987385] / 16000000 / supported |
| X minus earlier approximate 200000 / interval | 73 / [-196535, 196681] |
| Largest later H−R / excess over primary / larger samples | 38997401 / 0 / 0 |
| Coverage | completed sampled window; sampled, not continuous peaks |

## control: 1000000 groups, attempt 2

[Raw stdout](evidence/count-sum/control-r2/stdout.log) · [plan/stderr](evidence/count-sum/control-r2/stderr.log) · [analysis](evidence/count-sum/control-r2/analysis.json).

| Check | Observed / comparison |
|---|---|
| Outcome / exit / samples | correct / 0 / 3820 |
| Primary stdout line / elapsed µs | 116 / 736129 |
| R / predicted R | 31522816 / 31522816 |
| H / predicted containers | 70520217 / 70320144 |
| X / counter interval / primary verdict | 200073 / [3465, 396681] / **supported** |
| Measured H/R | 2.237117 |
| Sampled pool peak / prediction / verdict | 175251456 / 175251456 / supported |
| Full-process pool peak / prediction / verdict | 258097152 / 258097152 / supported |
| Sampled allocator peak / cgroup peak | 199178760 / 208613376 |
| Held-result end: line / R / H | 3820 / 0 / 16790777 |
| End H interval / minimum / verdict | [16594169, 16987385] / 16000000 / supported |
| X minus earlier approximate 200000 / interval | 73 / [-196535, 196681] |
| Largest later H−R / excess over primary / larger samples | 38997401 / 0 / 0 |
| Coverage | completed sampled window; sampled, not continuous peaks |

## control: 1000000 groups, attempt 3

[Raw stdout](evidence/count-sum/control-r3/stdout.log) · [plan/stderr](evidence/count-sum/control-r3/stderr.log) · [analysis](evidence/count-sum/control-r3/analysis.json).

| Check | Observed / comparison |
|---|---|
| Outcome / exit / samples | correct / 0 / 2567 |
| Primary stdout line / elapsed µs | 111 / 641560 |
| R / predicted R | 31522816 / 31522816 |
| H / predicted containers | 70520217 / 70320144 |
| X / counter interval / primary verdict | 200073 / [3465, 396681] / **supported** |
| Measured H/R | 2.237117 |
| Sampled pool peak / prediction / verdict | 175251456 / 175251456 / supported |
| Full-process pool peak / prediction / verdict | 258097152 / 258097152 / supported |
| Sampled allocator peak / cgroup peak | 199178760 / 209358848 |
| Held-result end: line / R / H | 2567 / 0 / 16790777 |
| End H interval / minimum / verdict | [16594169, 16987385] / 16000000 / supported |
| X minus earlier approximate 200000 / interval | 73 / [-196535, 196681] |
| Largest later H−R / excess over primary / larger samples | 38997401 / 0 / 0 |
| Coverage | completed sampled window; sampled, not continuous peaks |

## count-sum: 1000000 groups, attempt 1

[Raw stdout](evidence/count-sum/g1000000-r1/stdout.log) · [plan/stderr](evidence/count-sum/g1000000-r1/stderr.log) · [analysis](evidence/count-sum/g1000000-r1/analysis.json).

| Check | Observed / comparison |
|---|---|
| Outcome / exit / samples | correct / 0 / 2787 |
| Primary stdout line / elapsed µs | 111 / 658657 |
| R / predicted R | 39911424 / 39911424 |
| H / predicted containers | 78910621 / 78708752 |
| X / counter interval / primary verdict | 201869 / [5261, 398477] / **supported** |
| Measured H/R | 1.977144 |
| Sampled pool peak / prediction / verdict | 183640064 / 183640064 / supported |
| Full-process pool peak / prediction / verdict | 258097152 / 258097152 / supported |
| Sampled allocator peak / cgroup peak | 207569436 / 217747456 |
| Held-result end: line / R / H | 2787 / 0 / 25180909 |
| End H interval / minimum / verdict | [24984301, 25377517] / 24000000 / supported |
| X minus earlier approximate 200000 / interval | 1869 / [-194739, 198477] |
| Largest later H−R / excess over primary / larger samples | 38999197 / 0 / 0 |
| Cost comparison: peak R / sampled peak H | 54591488 / 78910621 |
| Peak H counter interval | [78714013, 79107229] |
| Hypothetical charge, exact / decimal bytes | 4094361600/38 / 107746357.894737 |
| Charge minus peak H / excess percent | 28835736.894737 / 36.542276% |
| Coverage | completed sampled window; sampled, not continuous peaks |

## count-sum: 1000000 groups, attempt 2

[Raw stdout](evidence/count-sum/g1000000-r2/stdout.log) · [plan/stderr](evidence/count-sum/g1000000-r2/stderr.log) · [analysis](evidence/count-sum/g1000000-r2/analysis.json).

| Check | Observed / comparison |
|---|---|
| Outcome / exit / samples | correct / 0 / 2618 |
| Primary stdout line / elapsed µs | 109 / 642549 |
| R / predicted R | 39911424 / 39911424 |
| H / predicted containers | 78910621 / 78708752 |
| X / counter interval / primary verdict | 201869 / [5261, 398477] / **supported** |
| Measured H/R | 1.977144 |
| Sampled pool peak / prediction / verdict | 183640064 / 183640064 / supported |
| Full-process pool peak / prediction / verdict | 258097152 / 258097152 / supported |
| Sampled allocator peak / cgroup peak | 207569436 / 217583616 |
| Held-result end: line / R / H | 2618 / 0 / 25180909 |
| End H interval / minimum / verdict | [24984301, 25377517] / 24000000 / supported |
| X minus earlier approximate 200000 / interval | 1869 / [-194739, 198477] |
| Largest later H−R / excess over primary / larger samples | 38999197 / 0 / 0 |
| Cost comparison: peak R / sampled peak H | 54591488 / 78910621 |
| Peak H counter interval | [78714013, 79107229] |
| Hypothetical charge, exact / decimal bytes | 4094361600/38 / 107746357.894737 |
| Charge minus peak H / excess percent | 28835736.894737 / 36.542276% |
| Coverage | completed sampled window; sampled, not continuous peaks |

## count-sum: 1000000 groups, attempt 3

[Raw stdout](evidence/count-sum/g1000000-r3/stdout.log) · [plan/stderr](evidence/count-sum/g1000000-r3/stderr.log) · [analysis](evidence/count-sum/g1000000-r3/analysis.json).

| Check | Observed / comparison |
|---|---|
| Outcome / exit / samples | correct / 0 / 2821 |
| Primary stdout line / elapsed µs | 124 / 740261 |
| R / predicted R | 39911424 / 39911424 |
| H / predicted containers | 78910621 / 78708752 |
| X / counter interval / primary verdict | 201869 / [5261, 398477] / **supported** |
| Measured H/R | 1.977144 |
| Sampled pool peak / prediction / verdict | 183640064 / 183640064 / supported |
| Full-process pool peak / prediction / verdict | 258097152 / 258097152 / supported |
| Sampled allocator peak / cgroup peak | 207569436 / 218099712 |
| Held-result end: line / R / H | 2821 / 0 / 25180909 |
| End H interval / minimum / verdict | [24984301, 25377517] / 24000000 / supported |
| X minus earlier approximate 200000 / interval | 1869 / [-194739, 198477] |
| Largest later H−R / excess over primary / larger samples | 38999197 / 0 / 0 |
| Cost comparison: peak R / sampled peak H | 54591488 / 78910621 |
| Peak H counter interval | [78714013, 79107229] |
| Hypothetical charge, exact / decimal bytes | 4094361600/38 / 107746357.894737 |
| Charge minus peak H / excess percent | 28835736.894737 / 36.542276% |
| Coverage | completed sampled window; sampled, not continuous peaks |

## count-sum: 2000000 groups, attempt 1

[Raw stdout](evidence/count-sum/g2000000-r1/stdout.log) · [plan/stderr](evidence/count-sum/g2000000-r1/stderr.log) · [analysis](evidence/count-sum/g2000000-r1/analysis.json).

| Check | Observed / comparison |
|---|---|
| Outcome / exit / samples | correct / 0 / 4671 |
| Primary stdout line / elapsed µs | 377 / 2304976 |
| R / predicted R | 79757312 / 79757312 |
| H / predicted containers | 157553836 / 157351952 |
| X / counter interval / primary verdict | 201884 / [5276, 398492] / **supported** |
| Measured H/R | 1.975416 |
| Sampled pool peak / prediction / verdict | 238166016 / 238166016 / supported |
| Full-process pool peak / prediction / verdict | 258097152 / 258097152 / supported |
| Sampled allocator peak / cgroup peak | 286212651 / 303636480 |
| Held-result end: line / R / H | 4671 / 0 / 50346733 |
| End H interval / minimum / verdict | [50150125, 50543341] / 48000000 / supported |
| X minus earlier approximate 200000 / interval | 1884 / [-194724, 198492] |
| Largest later H−R / excess over primary / larger samples | 77796524 / 0 / 0 |
| Cost comparison: peak R / sampled peak H | 109117440 / 157553836 |
| Peak H counter interval | [157357228, 157750444] |
| Hypothetical charge, exact / decimal bytes | 8183808000/38 / 215363368.421053 |
| Charge minus peak H / excess percent | 57809532.421053 / 36.691923% |
| Coverage | completed sampled window; sampled, not continuous peaks |

## count-sum: 2000000 groups, attempt 2

[Raw stdout](evidence/count-sum/g2000000-r2/stdout.log) · [plan/stderr](evidence/count-sum/g2000000-r2/stderr.log) · [analysis](evidence/count-sum/g2000000-r2/analysis.json).

| Check | Observed / comparison |
|---|---|
| Outcome / exit / samples | correct / 0 / 4395 |
| Primary stdout line / elapsed µs | 334 / 2007566 |
| R / predicted R | 79757312 / 79757312 |
| H / predicted containers | 157553836 / 157351952 |
| X / counter interval / primary verdict | 201884 / [5276, 398492] / **supported** |
| Measured H/R | 1.975416 |
| Sampled pool peak / prediction / verdict | 238166016 / 238166016 / supported |
| Full-process pool peak / prediction / verdict | 258097152 / 258097152 / supported |
| Sampled allocator peak / cgroup peak | 286212651 / 303132672 |
| Held-result end: line / R / H | 4395 / 0 / 50346733 |
| End H interval / minimum / verdict | [50150125, 50543341] / 48000000 / supported |
| X minus earlier approximate 200000 / interval | 1884 / [-194724, 198492] |
| Largest later H−R / excess over primary / larger samples | 77796524 / 0 / 0 |
| Cost comparison: peak R / sampled peak H | 109117440 / 157553836 |
| Peak H counter interval | [157357228, 157750444] |
| Hypothetical charge, exact / decimal bytes | 8183808000/38 / 215363368.421053 |
| Charge minus peak H / excess percent | 57809532.421053 / 36.691923% |
| Coverage | completed sampled window; sampled, not continuous peaks |

## count-sum: 2000000 groups, attempt 3

[Raw stdout](evidence/count-sum/g2000000-r3/stdout.log) · [plan/stderr](evidence/count-sum/g2000000-r3/stderr.log) · [analysis](evidence/count-sum/g2000000-r3/analysis.json).

| Check | Observed / comparison |
|---|---|
| Outcome / exit / samples | correct / 0 / 4437 |
| Primary stdout line / elapsed µs | 326 / 1908871 |
| R / predicted R | 79757312 / 79757312 |
| H / predicted containers | 157553836 / 157351952 |
| X / counter interval / primary verdict | 201884 / [5276, 398492] / **supported** |
| Measured H/R | 1.975416 |
| Sampled pool peak / prediction / verdict | 238166016 / 238166016 / supported |
| Full-process pool peak / prediction / verdict | 258097152 / 258097152 / supported |
| Sampled allocator peak / cgroup peak | 286212651 / 304050176 |
| Held-result end: line / R / H | 4437 / 0 / 50346733 |
| End H interval / minimum / verdict | [50150125, 50543341] / 48000000 / supported |
| X minus earlier approximate 200000 / interval | 1884 / [-194724, 198492] |
| Largest later H−R / excess over primary / larger samples | 77796524 / 0 / 0 |
| Cost comparison: peak R / sampled peak H | 109117440 / 157553836 |
| Peak H counter interval | [157357228, 157750444] |
| Hypothetical charge, exact / decimal bytes | 8183808000/38 / 215363368.421053 |
| Charge minus peak H / excess percent | 57809532.421053 / 36.691923% |
| Coverage | completed sampled window; sampled, not continuous peaks |

## count-sum: 8000000 groups, attempt 1

[Raw stdout](evidence/count-sum/g8000000-r1/stdout.log) · [plan/stderr](evidence/count-sum/g8000000-r1/stderr.log) · [analysis](evidence/count-sum/g8000000-r1/analysis.json).

| Check | Observed / comparison |
|---|---|
| Outcome / exit / samples | correct / 0 / 11212 |
| Primary stdout line / elapsed µs | 3535 / 21269617 |
| R / predicted R | 318832640 / 318832640 |
| H / predicted containers | 629413036 / 629211152 |
| X / counter interval / primary verdict | 201884 / [5276, 398492] / **supported** |
| Measured H/R | 1.974117 |
| Sampled pool peak / prediction / verdict | 565321728 / 565321728 / supported |
| Full-process pool peak / prediction / verdict | 565321728 / 565321728 / supported |
| Sampled allocator peak / cgroup peak | 758071851 / 747081728 |
| Held-result end: line / R / H | 11212 / 0 / 201341677 |
| End H interval / minimum / verdict | [201145069, 201538285] / 192000000 / supported |
| X minus earlier approximate 200000 / interval | 1884 / [-194724, 198492] |
| Largest later H−R / excess over primary / larger samples | 310580396 / 0 / 0 |
| Cost comparison: peak R / sampled peak H | 436273152 / 629413036 |
| Peak H counter interval | [629216428, 629609644] |
| Hypothetical charge, exact / decimal bytes | 32720486400/38 / 861065431.578947 |
| Charge minus peak H / excess percent | 231652395.578947 / 36.804512% |
| Coverage | completed sampled window; sampled, not continuous peaks |

## count-sum: 8000000 groups, attempt 2

[Raw stdout](evidence/count-sum/g8000000-r2/stdout.log) · [plan/stderr](evidence/count-sum/g8000000-r2/stderr.log) · [analysis](evidence/count-sum/g8000000-r2/analysis.json).

| Check | Observed / comparison |
|---|---|
| Outcome / exit / samples | correct / 0 / 11100 |
| Primary stdout line / elapsed µs | 3228 / 20998461 |
| R / predicted R | 318832640 / 318832640 |
| H / predicted containers | 629413036 / 629211152 |
| X / counter interval / primary verdict | 201884 / [5276, 398492] / **supported** |
| Measured H/R | 1.974117 |
| Sampled pool peak / prediction / verdict | 565321728 / 565321728 / supported |
| Full-process pool peak / prediction / verdict | 565321728 / 565321728 / supported |
| Sampled allocator peak / cgroup peak | 758071851 / 746430464 |
| Held-result end: line / R / H | 11100 / 0 / 201341677 |
| End H interval / minimum / verdict | [201145069, 201538285] / 192000000 / supported |
| X minus earlier approximate 200000 / interval | 1884 / [-194724, 198492] |
| Largest later H−R / excess over primary / larger samples | 310580396 / 0 / 0 |
| Cost comparison: peak R / sampled peak H | 436273152 / 629413036 |
| Peak H counter interval | [629216428, 629609644] |
| Hypothetical charge, exact / decimal bytes | 32720486400/38 / 861065431.578947 |
| Charge minus peak H / excess percent | 231652395.578947 / 36.804512% |
| Coverage | completed sampled window; sampled, not continuous peaks |

## count-sum: 8000000 groups, attempt 3

[Raw stdout](evidence/count-sum/g8000000-r3/stdout.log) · [plan/stderr](evidence/count-sum/g8000000-r3/stderr.log) · [analysis](evidence/count-sum/g8000000-r3/analysis.json).

| Check | Observed / comparison |
|---|---|
| Outcome / exit / samples | correct / 0 / 11746 |
| Primary stdout line / elapsed µs | 3570 / 21416083 |
| R / predicted R | 318832640 / 318832640 |
| H / predicted containers | 629413036 / 629211152 |
| X / counter interval / primary verdict | 201884 / [5276, 398492] / **supported** |
| Measured H/R | 1.974117 |
| Sampled pool peak / prediction / verdict | 565321728 / 565321728 / supported |
| Full-process pool peak / prediction / verdict | 565321728 / 565321728 / supported |
| Sampled allocator peak / cgroup peak | 758071851 / 746557440 |
| Held-result end: line / R / H | 11746 / 0 / 201341677 |
| End H interval / minimum / verdict | [201145069, 201538285] / 192000000 / supported |
| X minus earlier approximate 200000 / interval | 1884 / [-194724, 198492] |
| Largest later H−R / excess over primary / larger samples | 310580396 / 0 / 0 |
| Cost comparison: peak R / sampled peak H | 436273152 / 629413036 |
| Peak H counter interval | [629216428, 629609644] |
| Hypothetical charge, exact / decimal bytes | 32720486400/38 / 861065431.578947 |
| Charge minus peak H / excess percent | 231652395.578947 / 36.804512% |
| Coverage | completed sampled window; sampled, not continuous peaks |

## count-sum: 16000000 groups, attempt 1

[Raw stdout](evidence/count-sum/g16000000-r1/stdout.log) · [plan/stderr](evidence/count-sum/g16000000-r1/stderr.log) · [analysis](evidence/count-sum/g16000000-r1/analysis.json).

| Check | Observed / comparison |
|---|---|
| Outcome / exit / samples | correct / 0 / 15413 |
| Primary stdout line / elapsed µs | 12855 / 78396360 |
| R / predicted R | 637599744 / 637599744 |
| H / predicted containers | 1258558637 / 1258356752 |
| X / counter interval / primary verdict | 201885 / [5277, 398493] / **supported** |
| Measured H/R | 1.973901 |
| Sampled pool peak / prediction / verdict | 1001529344 / 1001529344 / supported |
| Full-process pool peak / prediction / verdict | 1001529344 / 1001529344 / supported |
| Sampled allocator peak / cgroup peak | 1387217455 / 1343442944 |
| Held-result end: line / R / H | 15413 / 0 / 402668270 |
| End H interval / minimum / verdict | [402471662, 402864878] / 384000000 / supported |
| X minus earlier approximate 200000 / interval | 1885 / [-194723, 198493] |
| Largest later H−R / excess over primary / larger samples | 620958893 / 0 / 0 |
| Cost comparison: peak R / sampled peak H | 872480768 / 1258558637 |
| Peak H counter interval | [1258362029, 1258755245] |
| Hypothetical charge, exact / decimal bytes | 65436057600/38 / 1722001515.789474 |
| Charge minus peak H / excess percent | 463442878.789474 / 36.823304% |
| Coverage | completed sampled window; sampled, not continuous peaks |

## count-sum: 16000000 groups, attempt 2

[Raw stdout](evidence/count-sum/g16000000-r2/stdout.log) · [plan/stderr](evidence/count-sum/g16000000-r2/stderr.log) · [analysis](evidence/count-sum/g16000000-r2/analysis.json).

| Check | Observed / comparison |
|---|---|
| Outcome / exit / samples | correct / 0 / 15129 |
| Primary stdout line / elapsed µs | 12568 / 76429022 |
| R / predicted R | 637599744 / 637599744 |
| H / predicted containers | 1258558637 / 1258356752 |
| X / counter interval / primary verdict | 201885 / [5277, 398493] / **supported** |
| Measured H/R | 1.973901 |
| Sampled pool peak / prediction / verdict | 1001529344 / 1001529344 / supported |
| Full-process pool peak / prediction / verdict | 1001529344 / 1001529344 / supported |
| Sampled allocator peak / cgroup peak | 1387217455 / 1343881216 |
| Held-result end: line / R / H | 15129 / 0 / 402668270 |
| End H interval / minimum / verdict | [402471662, 402864878] / 384000000 / supported |
| X minus earlier approximate 200000 / interval | 1885 / [-194723, 198493] |
| Largest later H−R / excess over primary / larger samples | 620958893 / 0 / 0 |
| Cost comparison: peak R / sampled peak H | 872480768 / 1258558637 |
| Peak H counter interval | [1258362029, 1258755245] |
| Hypothetical charge, exact / decimal bytes | 65436057600/38 / 1722001515.789474 |
| Charge minus peak H / excess percent | 463442878.789474 / 36.823304% |
| Coverage | completed sampled window; sampled, not continuous peaks |

## count-sum: 16000000 groups, attempt 3

[Raw stdout](evidence/count-sum/g16000000-r3/stdout.log) · [plan/stderr](evidence/count-sum/g16000000-r3/stderr.log) · [analysis](evidence/count-sum/g16000000-r3/analysis.json).

| Check | Observed / comparison |
|---|---|
| Outcome / exit / samples | correct / 0 / 15244 |
| Primary stdout line / elapsed µs | 12676 / 76756912 |
| R / predicted R | 637599744 / 637599744 |
| H / predicted containers | 1258558637 / 1258356752 |
| X / counter interval / primary verdict | 201885 / [5277, 398493] / **supported** |
| Measured H/R | 1.973901 |
| Sampled pool peak / prediction / verdict | 1001529344 / 1001529344 / supported |
| Full-process pool peak / prediction / verdict | 1001529344 / 1001529344 / supported |
| Sampled allocator peak / cgroup peak | 1387217455 / 1343123456 |
| Held-result end: line / R / H | 15244 / 0 / 402668270 |
| End H interval / minimum / verdict | [402471662, 402864878] / 384000000 / supported |
| X minus earlier approximate 200000 / interval | 1885 / [-194723, 198493] |
| Largest later H−R / excess over primary / larger samples | 620958893 / 0 / 0 |
| Cost comparison: peak R / sampled peak H | 872480768 / 1258558637 |
| Peak H counter interval | [1258362029, 1258755245] |
| Hypothetical charge, exact / decimal bytes | 65436057600/38 / 1722001515.789474 |
| Charge minus peak H / excess percent | 463442878.789474 / 36.823304% |
| Coverage | completed sampled window; sampled, not continuous peaks |

## Interpretation and limits

The primary arithmetic was derived before measurement. Its source inventory
adds SUM's Int64 vector but no validity bitmap on this input. The table/key/
index layouts were rechecked, not fitted. Its leading factor is 75/38 rather
than an extrapolation of the earlier COUNT-only ratio. A matching recorded R
and container residual supports that prediction for this tested shape; it
does not directly observe the private hash-table capacity or prove an
all-times memory bound.

The held-result sample is taken after collection, before result validation
and drop. R=0 means the pool has returned to its input baseline, not that the
entire process pool is zero. H is still whole-process net growth. The output
prediction concerns three Int64 arrays whose logical value size was derived
as 24 bytes per group [derivation S1, S2, S4–S6, S11]. No earlier held-result
bytes-per-group measurement entered that derivation.

## Evidence and validation

Each attempt directory contains untouched stdout and stderr, their
`report-input.log` concatenation, a strict `summary.jsonl`, preflight and the
fixed checker's `analysis.json`. The analysis preserves each baseline,
primary witness, end reading, first pool decrease, peak-H point, counter
bounds, later-gap comparison and full-process reservation peak. The systemd
footer is preserved but is not substituted for sampled cgroup readings.

All fifteen strict reports exited 0, retaining the warning **sampled,
sequential readings; transient peaks may be missed**. Reanalysis of every
closed log reproduced `analysis.json` byte for byte. All concatenations
matched their original streams. Frozen document/checker hashes and the
selector hash are unchanged. Native executable and harness source hashes
match before and after the series. See the [validation record](evidence/count-sum/validation.txt)
and [evidence checksums](evidence/count-sum/SHA256SUMS).

The unchanged selector is the Rust source embedded in
[the first no-spill result](no-spill-result.md), SHA-256
`53c41d619b12a685d83bbba144a3f18790b40ee11def0ebf401ab4d8b14210fa`.
The [new checker](evidence/count-sum/analysis/main.rs) checks its selected
sample against the raw trace and applies the new frozen formulas. The old
selector's ratio-band verdict is not consumed. Interval-edge tests reject
wrong R and preserve undecided intervals rather than widening acceptance.

Two read-only negative controls were also checked against the final raw data.
Deliberately labeling the first 1M COUNT+SUM trace as 2M produced
`contradicted`. Supplying an empty raw log with its real selection was
rejected with `selector coverage mismatch` and exit 4. Neither control ran a
query or changed a trace, prediction, checker or reported attempt.

The repository's eight-task gate passed at preregistration commit `cf06a1d`,
with a receipt verified against that exact commit and 169 declared inputs.
The measured executable was rebuilt natively in Linux before the series.
The diagnostic tests check query selection, SUM output and peak tracking.
The named adversarial OOM test remains present; this series does not turn it
into a safety guarantee. No production admission, adapter, sampler or Lean
behavior changed. DataFusion was not patched.

## What is still unknown

- We did not instrument private capacities or resize events. Their relation
  to the witness is inferred from source and matching arithmetic.
- Five-millisecond sampling can miss short events. Readings are sequential.
  Counter intervals do not remove that temporal limitation. Sampled peaks
  are not guaranteed continuous peaks or a substitute for cgroup charge.
- X includes all process growth outside the named containers. Its tolerance
  is measured, not contractual. Its exact allocation attribution is unknown.
- Input, result and other process buffers are not isolated by H. We sampled
  with the result held, not after its eventual destruction.
- A different toolchain, architecture, null/filter path, key type, spilling,
  aggregate, batch size or concurrency can change this arithmetic. No such
  generalization was tested here.
- A factor times peak reservation is only the requested retrospective cost
  comparison. It has not been installed or proved sufficient as an admission
  mechanism. The claim remains experimental cooperative admission, not OOM
  protection.

The [procedure record](contract-procedure.md) identifies the judgment calls,
including the container inventory, capacity assumptions, sampling visibility,
empirical tolerance and user-confirmed cost comparison.
