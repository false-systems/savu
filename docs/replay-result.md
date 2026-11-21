# Stage 4 replay: per-trace results

Source commit: `ed212662ce13f0a0138a2c50c8856771b15afd14`. Read-only analyzer: `ed21266`. No new query runs.

208 canonical measured attempts were read. 39 contain complete pool effects. The analyzer exits **4** because coverage is partial. One historical group trace is malformed and is not salvaged. Full machine-readable fields are in [results.json](evidence/program-replay/results.json). Method and assumptions are in [replay-method.md](replay-method.md).

All bytes below compare query charge with **whole-process allocator growth H above baseline**, not isolated aggregate holdings or physical charge. Maxima are of recorded readings. They are not continuous peaks. The 33 completed traces have full observed lifetimes; six cancellations cover only the cancelled path. The same request schedule is assumed. All 39 use L=4294967296, M=67108864, inner pool=3221225472; individual input baselines remain in JSON.

## Present guard

Acceptance is read from successful pool effects, not recomputed from an invented observation. Call-time kernel observations and thus numerical guard charge, charge/peak ratio and charge-excess checks are **unknown for every row**. No infallible growth occurs in these query windows. No completion beyond a cancelled path is inferred.

| Trace | Actual result | Successful grow decisions | First recorded refusal | Replay completion |
|---|---|---:|---|---|
| program-stage1/cancel-count-g8000000-r1 | cancelled_at_target | 20 | none | cancelled; continuation unknown |
| program-stage1/cancel-count-g8000000-r2 | cancelled_at_target | 20 | none | cancelled; continuation unknown |
| program-stage1/cancel-count-g8000000-r3 | cancelled_at_target | 20 | none | cancelled; continuation unknown |
| program-stage1/cancel-string-varying-g8000000-r1 | cancelled_at_target | 34 | none | cancelled; continuation unknown |
| program-stage1/cancel-string-varying-g8000000-r2 | cancelled_at_target | 34 | none | cancelled; continuation unknown |
| program-stage1/cancel-string-varying-g8000000-r3 | cancelled_at_target | 34 | none | cancelled; continuation unknown |
| program-stage1/capacity-g1048576-r1 | correct | 14 | none | recorded completion; numeric replay unknown |
| program-stage1/capacity-g1048576-r2 | correct | 14 | none | recorded completion; numeric replay unknown |
| program-stage1/capacity-g1048576-r3 | correct | 14 | none | recorded completion; numeric replay unknown |
| program-stage1/capacity-g1048577-r1 | correct | 15 | none | recorded completion; numeric replay unknown |
| program-stage1/capacity-g1048577-r2 | correct | 15 | none | recorded completion; numeric replay unknown |
| program-stage1/capacity-g1048577-r3 | correct | 15 | none | recorded completion; numeric replay unknown |
| program-stage1/control-r1 | correct | 14 | none | recorded completion; numeric replay unknown |
| program-stage1/control-r2 | correct | 14 | none | recorded completion; numeric replay unknown |
| program-stage1/control-r3 | correct | 14 | none | recorded completion; numeric replay unknown |
| program-stage1/teardown-count-g1000000-r1 | correct | 14 | none | recorded completion; numeric replay unknown |
| program-stage1/teardown-count-g1000000-r2 | correct | 14 | none | recorded completion; numeric replay unknown |
| program-stage1/teardown-count-g1000000-r3 | correct | 14 | none | recorded completion; numeric replay unknown |
| program-stage1/teardown-count-g8000000-r1 | correct | 20 | none | recorded completion; numeric replay unknown |
| program-stage1/teardown-count-g8000000-r2 | correct | 20 | none | recorded completion; numeric replay unknown |
| program-stage1/teardown-count-g8000000-r3 | correct | 20 | none | recorded completion; numeric replay unknown |
| program-stage1/teardown-string-fixed-g1000000-r1 | correct | 17 | none | recorded completion; numeric replay unknown |
| program-stage1/teardown-string-fixed-g1000000-r2 | correct | 17 | none | recorded completion; numeric replay unknown |
| program-stage1/teardown-string-fixed-g1000000-r3 | correct | 17 | none | recorded completion; numeric replay unknown |
| program-stage1/teardown-string-fixed-g8000000-r1 | correct | 26 | none | recorded completion; numeric replay unknown |
| program-stage1/teardown-string-fixed-g8000000-r2 | correct | 26 | none | recorded completion; numeric replay unknown |
| program-stage1/teardown-string-fixed-g8000000-r3 | correct | 26 | none | recorded completion; numeric replay unknown |
| program-stage1/teardown-string-varying-g1000000-r1 | correct | 22 | none | recorded completion; numeric replay unknown |
| program-stage1/teardown-string-varying-g1000000-r2 | correct | 22 | none | recorded completion; numeric replay unknown |
| program-stage1/teardown-string-varying-g1000000-r3 | correct | 22 | none | recorded completion; numeric replay unknown |
| program-stage1/teardown-string-varying-g8000000-r1 | correct | 34 | none | recorded completion; numeric replay unknown |
| program-stage1/teardown-string-varying-g8000000-r2 | correct | 34 | none | recorded completion; numeric replay unknown |
| program-stage1/teardown-string-varying-g8000000-r3 | correct | 34 | none | recorded completion; numeric replay unknown |
| program-stage1/teardown-sum-g1000000-r1 | correct | 14 | none | recorded completion; numeric replay unknown |
| program-stage1/teardown-sum-g1000000-r2 | correct | 14 | none | recorded completion; numeric replay unknown |
| program-stage1/teardown-sum-g1000000-r3 | correct | 14 | none | recorded completion; numeric replay unknown |
| program-stage1/teardown-sum-g8000000-r1 | correct | 20 | none | recorded completion; numeric replay unknown |
| program-stage1/teardown-sum-g8000000-r2 | correct | 20 | none | recorded completion; numeric replay unknown |
| program-stage1/teardown-sum-g8000000-r3 | correct | 20 | none | recorded completion; numeric replay unknown |

## Plain releasing ledger

Charges exclude P0 and M for the H comparison; admission includes both. `clear` means H exceeds charge by more than the sum of the two counter bounds. A positive point excess within that bound is undecided. Line numbers refer to canonical stdout. The event ledger follows file order; readings are not atomic across counters.

| Trace | First refusal | Path verdict | Peak query charge | Recorded H maximum | Charge over H maximum | Excess readings: point / clear | Maximum point excess (line) |
|---|---|---|---:|---:|---:|---:|---|
| program-stage1/cancel-count-g8000000-r1 | none | all prefix requests pass; cancelled | 369164288 | 562286021 | -34.3458% | 4192 / 3388 | 419500288 (3395) |
| program-stage1/cancel-count-g8000000-r2 | none | all prefix requests pass; cancelled | 369164288 | 562286021 | -34.3458% | 4070 / 3261 | 419500288 (3268) |
| program-stage1/cancel-count-g8000000-r3 | none | all prefix requests pass; cancelled | 369164288 | 562286021 | -34.3458% | 3949 / 3144 | 419500288 (3151) |
| program-stage1/cancel-string-varying-g8000000-r1 | none | all prefix requests pass; cancelled | 838984864 | 1199885821 | -30.0779% | 4352 / 3552 | 922882240 (3557) |
| program-stage1/cancel-string-varying-g8000000-r2 | none | all prefix requests pass; cancelled | 838984864 | 1199885821 | -30.0779% | 4299 / 3492 | 922882240 (3497) |
| program-stage1/cancel-string-varying-g8000000-r3 | none | all prefix requests pass; cancelled | 838984864 | 1199885821 | -30.0779% | 4140 / 3335 | 922882240 (3340) |
| program-stage1/capacity-g1048576-r1 | none | all recorded requests pass; complete path | 46202880 | 70518270 | -34.4810% | 3324 / 2517 | 38995454 (131) |
| program-stage1/capacity-g1048576-r2 | none | all recorded requests pass; complete path | 46202880 | 70518270 | -34.4810% | 3272 / 2472 | 38995454 (124) |
| program-stage1/capacity-g1048576-r3 | none | all recorded requests pass; complete path | 46202880 | 70518270 | -34.4810% | 3346 / 2530 | 38995454 (125) |
| program-stage1/capacity-g1048577-r1 | none | all recorded requests pass; complete path | 62980096 | 70518270 | -10.6897% | 3226 / 2424 | 38995454 (124) |
| program-stage1/capacity-g1048577-r2 | none | all recorded requests pass; complete path | 62980096 | 70518270 | -10.6897% | 3219 / 2417 | 38995454 (118) |
| program-stage1/capacity-g1048577-r3 | none | all recorded requests pass; complete path | 62980096 | 70518270 | -10.6897% | 3107 / 2312 | 38995454 (120) |
| program-stage1/control-r1 | none | all recorded requests pass; complete path | 46202880 | 70518270 | -34.4810% | 3321 / 2516 | 38995454 (136) |
| program-stage1/control-r2 | none | all recorded requests pass; complete path | 46202880 | 70518270 | -34.4810% | 3531 / 2727 | 38995454 (147) |
| program-stage1/control-r3 | none | all recorded requests pass; complete path | 46202880 | 70518270 | -34.4810% | 3710 / 2904 | 38995454 (126) |
| program-stage1/teardown-count-g1000000-r1 | none | all recorded requests pass; complete path | 46202880 | 70518270 | -34.4810% | 3387 / 2584 | 38995454 (133) |
| program-stage1/teardown-count-g1000000-r2 | none | all recorded requests pass; complete path | 46202880 | 70518270 | -34.4810% | 3510 / 2709 | 38995454 (137) |
| program-stage1/teardown-count-g1000000-r3 | none | all recorded requests pass; complete path | 46202880 | 70518270 | -34.4810% | 3504 / 2697 | 38995454 (132) |
| program-stage1/teardown-count-g8000000-r1 | none | all recorded requests pass; complete path | 369164288 | 562300429 | -34.3475% | 14045 / 13236 | 310576653 (4394) |
| program-stage1/teardown-count-g8000000-r2 | none | all recorded requests pass; complete path | 369164288 | 562300429 | -34.3475% | 12683 / 11877 | 310576653 (3588) |
| program-stage1/teardown-count-g8000000-r3 | none | all recorded requests pass; complete path | 369164288 | 562300429 | -34.3475% | 12706 / 11899 | 310576653 (3586) |
| program-stage1/teardown-string-fixed-g1000000-r1 | none | all recorded requests pass; complete path | 88204448 | 133498422 | -33.9285% | 3774 / 2969 | 74654102 (173) |
| program-stage1/teardown-string-fixed-g1000000-r2 | none | all recorded requests pass; complete path | 88204448 | 133498422 | -33.9285% | 3758 / 2954 | 74654102 (172) |
| program-stage1/teardown-string-fixed-g1000000-r3 | none | all recorded requests pass; complete path | 88204448 | 133498422 | -33.9285% | 3774 / 2969 | 74654102 (170) |
| program-stage1/teardown-string-fixed-g8000000-r1 | none | all recorded requests pass; complete path | 704767136 | 1065682501 | -33.8671% | 13536 / 12732 | 595796389 (3902) |
| program-stage1/teardown-string-fixed-g8000000-r2 | none | all recorded requests pass; complete path | 704767136 | 1065682501 | -33.8671% | 13637 / 12835 | 595796389 (3854) |
| program-stage1/teardown-string-fixed-g8000000-r3 | none | all recorded requests pass; complete path | 704767136 | 1065682501 | -33.8671% | 13847 / 13044 | 595796389 (3998) |
| program-stage1/teardown-string-varying-g1000000-r1 | none | all recorded requests pass; complete path | 104981664 | 150275638 | -30.1406% | 3605 / 2806 | 74654102 (176) |
| program-stage1/teardown-string-varying-g1000000-r2 | none | all recorded requests pass; complete path | 104981664 | 150275638 | -30.1406% | 3639 / 2832 | 74654102 (172) |
| program-stage1/teardown-string-varying-g1000000-r3 | none | all recorded requests pass; complete path | 104981664 | 150275638 | -30.1406% | 3598 / 2796 | 74654102 (168) |
| program-stage1/teardown-string-varying-g8000000-r1 | none | all recorded requests pass; complete path | 838984864 | 1199900229 | -30.0788% | 12564 / 11757 | 595796389 (3595) |
| program-stage1/teardown-string-varying-g8000000-r2 | none | all recorded requests pass; complete path | 838984864 | 1199900229 | -30.0788% | 12539 / 11733 | 595796389 (3633) |
| program-stage1/teardown-string-varying-g8000000-r3 | none | all recorded requests pass; complete path | 838984864 | 1199900229 | -30.0788% | 12575 / 11772 | 595796389 (3629) |
| program-stage1/teardown-sum-g1000000-r1 | none | all recorded requests pass; complete path | 54591488 | 78908618 | -30.8168% | 3409 / 2603 | 38997194 (134) |
| program-stage1/teardown-sum-g1000000-r2 | none | all recorded requests pass; complete path | 54591488 | 78908618 | -30.8168% | 3461 / 2655 | 38997194 (130) |
| program-stage1/teardown-sum-g1000000-r3 | none | all recorded requests pass; complete path | 54591488 | 78908618 | -30.8168% | 3341 / 2537 | 38997194 (127) |
| program-stage1/teardown-sum-g8000000-r1 | none | all recorded requests pass; complete path | 436273152 | 629411033 | -30.6855% | 12695 / 11889 | 310578393 (3592) |
| program-stage1/teardown-sum-g8000000-r2 | none | all recorded requests pass; complete path | 436273152 | 629411033 | -30.6855% | 12757 / 11953 | 310578393 (3642) |
| program-stage1/teardown-sum-g8000000-r3 | none | all recorded requests pass; complete path | 436273152 | 629411033 | -30.6855% | 11316 / 10509 | 310578393 (3091) |

## Datasheet factor with kept peak, s=0 benchmark

Charges exclude P0 and M for the H comparison; admission includes both. `clear` means H exceeds charge by more than the sum of the two counter bounds. A positive point excess within that bound is undecided. Line numbers refer to canonical stdout. The event ledger follows file order; readings are not atomic across counters.

| Trace | First refusal | Path verdict | Peak query charge | Recorded H maximum | Charge over H maximum | Excess readings: point / clear | Maximum point excess (line) |
|---|---|---|---:|---:|---:|---:|---|
| program-stage1/cancel-count-g8000000-r1 | none | all prefix requests pass; cancelled | 824466910 | 562286021 | 46.6277% | 301 / 1 | 471708 (10) |
| program-stage1/cancel-count-g8000000-r2 | none | all prefix requests pass; cancelled | 824466910 | 562286021 | 46.6277% | 283 / 1 | 471708 (10) |
| program-stage1/cancel-count-g8000000-r3 | none | all prefix requests pass; cancelled | 824466910 | 562286021 | 46.6277% | 267 / 1 | 746140 (10) |
| program-stage1/cancel-string-varying-g8000000-r1 | none | all prefix requests pass; cancelled | 1666317161 | 1199885821 | 38.8730% | 300 / 1 | 375500 (10) |
| program-stage1/cancel-string-varying-g8000000-r2 | none | all prefix requests pass; cancelled | 1666317161 | 1199885821 | 38.8730% | 286 / 2 | 848596 (10) |
| program-stage1/cancel-string-varying-g8000000-r3 | none | all prefix requests pass; cancelled | 1666317161 | 1199885821 | 38.8730% | 282 / 2 | 713420 (10) |
| program-stage1/capacity-g1048576-r1 | none | all recorded requests pass; complete path | 103186432 | 70518270 | 46.3258% | 42 / 1 | 235632 (10) |
| program-stage1/capacity-g1048576-r2 | none | all recorded requests pass; complete path | 103186432 | 70518270 | 46.3258% | 38 / 2 | 360221 (12) |
| program-stage1/capacity-g1048576-r3 | none | all recorded requests pass; complete path | 103186432 | 70518270 | 46.3258% | 40 / 2 | 299756 (10) |
| program-stage1/capacity-g1048577-r1 | none | all recorded requests pass; complete path | 140655548 | 70518270 | 99.4597% | 37 / 1 | 235632 (10) |
| program-stage1/capacity-g1048577-r2 | none | all recorded requests pass; complete path | 140655548 | 70518270 | 99.4597% | 38 / 2 | 471796 (10) |
| program-stage1/capacity-g1048577-r3 | none | all recorded requests pass; complete path | 140655548 | 70518270 | 99.4597% | 39 / 2 | 467692 (10) |
| program-stage1/control-r1 | none | all recorded requests pass; complete path | 103186432 | 70518270 | 46.3258% | 41 / 3 | 746228 (11) |
| program-stage1/control-r2 | none | all recorded requests pass; complete path | 103186432 | 70518270 | 46.3258% | 50 / 5 | 746228 (13) |
| program-stage1/control-r3 | none | all recorded requests pass; complete path | 103186432 | 70518270 | 46.3258% | 39 / 2 | 471796 (10) |
| program-stage1/teardown-count-g1000000-r1 | none | all recorded requests pass; complete path | 103186432 | 70518270 | 46.3258% | 42 / 3 | 360299 (12) |
| program-stage1/teardown-count-g1000000-r2 | none | all recorded requests pass; complete path | 103186432 | 70518270 | 46.3258% | 46 / 3 | 471796 (10) |
| program-stage1/teardown-count-g1000000-r3 | none | all recorded requests pass; complete path | 103186432 | 70518270 | 46.3258% | 44 / 3 | 360299 (12) |
| program-stage1/teardown-count-g8000000-r1 | none | all recorded requests pass; complete path | 824466910 | 562300429 | 46.6239% | 388 / 3 | 467692 (13) |
| program-stage1/teardown-count-g8000000-r2 | none | all recorded requests pass; complete path | 824466910 | 562300429 | 46.6239% | 310 / 3 | 360299 (12) |
| program-stage1/teardown-count-g8000000-r3 | none | all recorded requests pass; complete path | 824466910 | 562300429 | 46.6239% | 316 / 2 | 471796 (10) |
| program-stage1/teardown-string-fixed-g1000000-r1 | none | all recorded requests pass; complete path | 200035088 | 133498422 | 49.8408% | 46 / 3 | 729892 (11) |
| program-stage1/teardown-string-fixed-g1000000-r2 | none | all recorded requests pass; complete path | 200035088 | 133498422 | 49.8408% | 42 / 2 | 285604 (10) |
| program-stage1/teardown-string-fixed-g1000000-r3 | none | all recorded requests pass; complete path | 200035088 | 133498422 | 49.8408% | 42 / 2 | 424376 (10) |
| program-stage1/teardown-string-fixed-g8000000-r1 | none | all recorded requests pass; complete path | 1598311184 | 1065682501 | 49.9801% | 351 / 3 | 1303340 (11) |
| program-stage1/teardown-string-fixed-g8000000-r2 | none | all recorded requests pass; complete path | 1598311184 | 1065682501 | 49.9801% | 334 / 2 | 424376 (10) |
| program-stage1/teardown-string-fixed-g8000000-r3 | none | all recorded requests pass; complete path | 1598311184 | 1065682501 | 49.9801% | 339 / 2 | 285604 (10) |
| program-stage1/teardown-string-varying-g1000000-r1 | none | all recorded requests pass; complete path | 208505250 | 150275638 | 38.7485% | 43 / 3 | 1164068 (11) |
| program-stage1/teardown-string-varying-g1000000-r2 | none | all recorded requests pass; complete path | 208505250 | 150275638 | 38.7485% | 46 / 2 | 713508 (11) |
| program-stage1/teardown-string-varying-g1000000-r3 | none | all recorded requests pass; complete path | 208505250 | 150275638 | 38.7485% | 39 / 2 | 285604 (10) |
| program-stage1/teardown-string-varying-g8000000-r1 | none | all recorded requests pass; complete path | 1666317161 | 1199900229 | 38.8713% | 330 / 3 | 1164068 (11) |
| program-stage1/teardown-string-varying-g8000000-r2 | none | all recorded requests pass; complete path | 1666317161 | 1199900229 | 38.8713% | 294 / 2 | 285604 (10) |
| program-stage1/teardown-string-varying-g8000000-r3 | none | all recorded requests pass; complete path | 1666317161 | 1199900229 | 38.8713% | 314 / 3 | 1434412 (11) |
| program-stage1/teardown-sum-g1000000-r1 | none | all recorded requests pass; complete path | 107746358 | 78908618 | 36.5457% | 41 / 2 | 473472 (10) |
| program-stage1/teardown-sum-g1000000-r2 | none | all recorded requests pass; complete path | 107746358 | 78908618 | 36.5457% | 43 / 3 | 408808 (12) |
| program-stage1/teardown-sum-g1000000-r3 | none | all recorded requests pass; complete path | 107746358 | 78908618 | 36.5457% | 41 / 2 | 473472 (10) |
| program-stage1/teardown-sum-g8000000-r1 | none | all recorded requests pass; complete path | 861065432 | 629411033 | 36.8049% | 318 / 2 | 473472 (10) |
| program-stage1/teardown-sum-g8000000-r2 | none | all recorded requests pass; complete path | 861065432 | 629411033 | 36.8049% | 315 / 3 | 408808 (12) |
| program-stage1/teardown-sum-g8000000-r3 | none | all recorded requests pass; complete path | 861065432 | 629411033 | 36.8049% | 271 / 2 | 473472 (10) |

## Remaining room for an independently justified s

This is L−M−P0−ceil(kPmax), not a selected slack or a proven residual bound. Cancellation values are prefix-only.

| Trace | Bytes |
|---|---:|
| program-stage1/cancel-count-g8000000-r1 | 3274342946 |
| program-stage1/cancel-count-g8000000-r2 | 3274342946 |
| program-stage1/cancel-count-g8000000-r3 | 3274342946 |
| program-stage1/cancel-string-varying-g8000000-r1 | 2112484931 |
| program-stage1/cancel-string-varying-g8000000-r2 | 2112484931 |
| program-stage1/cancel-string-varying-g8000000-r3 | 2112484931 |
| program-stage1/capacity-g1048576-r1 | 3995623424 |
| program-stage1/capacity-g1048576-r2 | 3995623424 |
| program-stage1/capacity-g1048576-r3 | 3995623424 |
| program-stage1/capacity-g1048577-r1 | 3958154308 |
| program-stage1/capacity-g1048577-r2 | 3958154308 |
| program-stage1/capacity-g1048577-r3 | 3958154308 |
| program-stage1/control-r1 | 3995623424 |
| program-stage1/control-r2 | 3995623424 |
| program-stage1/control-r3 | 3995623424 |
| program-stage1/teardown-count-g1000000-r1 | 3995623424 |
| program-stage1/teardown-count-g1000000-r2 | 3995623424 |
| program-stage1/teardown-count-g1000000-r3 | 3995623424 |
| program-stage1/teardown-count-g8000000-r1 | 3274342946 |
| program-stage1/teardown-count-g8000000-r2 | 3274342946 |
| program-stage1/teardown-count-g8000000-r3 | 3274342946 |
| program-stage1/teardown-string-fixed-g1000000-r1 | 3706766952 |
| program-stage1/teardown-string-fixed-g1000000-r2 | 3706766952 |
| program-stage1/teardown-string-fixed-g1000000-r3 | 3706766952 |
| program-stage1/teardown-string-fixed-g8000000-r1 | 2308490856 |
| program-stage1/teardown-string-fixed-g8000000-r2 | 2308490856 |
| program-stage1/teardown-string-fixed-g8000000-r3 | 2308490856 |
| program-stage1/teardown-string-varying-g1000000-r1 | 3570297366 |
| program-stage1/teardown-string-varying-g1000000-r2 | 3570297366 |
| program-stage1/teardown-string-varying-g1000000-r3 | 3570297366 |
| program-stage1/teardown-string-varying-g8000000-r1 | 2112484931 |
| program-stage1/teardown-string-varying-g8000000-r2 | 2112484931 |
| program-stage1/teardown-string-varying-g8000000-r3 | 2112484931 |
| program-stage1/teardown-sum-g1000000-r1 | 3991063498 |
| program-stage1/teardown-sum-g1000000-r2 | 3991063498 |
| program-stage1/teardown-sum-g1000000-r3 | 3991063498 |
| program-stage1/teardown-sum-g8000000-r1 | 3237744424 |
| program-stage1/teardown-sum-g8000000-r2 | 3237744424 |
| program-stage1/teardown-sum-g8000000-r3 | 3237744424 |

## Older traces: incomplete decision coverage

For **each row and each of the three rules**, the first counterfactual refusal, completion, peak replay charge versus true sampled peak, and sample-excess test are unknown. The actual result below is not a replay result. Prefix-call logging is incomplete and omits releases. A missing outcome stays unknown, including process failures that did not emit query_result. Killed/refused traces are partial, not full peaks.

| Trace | Recorded query outcome | Coverage | Prefix growth lines |
|---|---|---|---:|
| batch-raw.tar.gz:run-1048576-1.log | physical_refusal | no complete pool-effect stream | 3 |
| batch-raw.tar.gz:run-1048576-2.log | physical_refusal | no complete pool-effect stream | 3 |
| batch-raw.tar.gz:run-1048576-3.log | physical_refusal | no complete pool-effect stream | 3 |
| batch-raw.tar.gz:run-16000000-1.log | unknown | no complete pool-effect stream | 1 |
| batch-raw.tar.gz:run-16000000-2.log | unknown | no complete pool-effect stream | 1 |
| batch-raw.tar.gz:run-16000000-3.log | unknown | no complete pool-effect stream | 1 |
| batch-raw.tar.gz:run-65536-1.log | physical_refusal | no complete pool-effect stream | 8 |
| batch-raw.tar.gz:run-65536-2.log | physical_refusal | no complete pool-effect stream | 8 |
| batch-raw.tar.gz:run-65536-3.log | physical_refusal | no complete pool-effect stream | 8 |
| batch-raw.tar.gz:run-8192-1.log | physical_refusal | no complete pool-effect stream | 8 |
| batch-raw.tar.gz:run-8192-2.log | physical_refusal | no complete pool-effect stream | 8 |
| batch-raw.tar.gz:run-8192-3.log | physical_refusal | no complete pool-effect stream | 8 |
| count-sum/control-r1 | correct | no complete pool-effect stream | 8 |
| count-sum/control-r2 | correct | no complete pool-effect stream | 8 |
| count-sum/control-r3 | correct | no complete pool-effect stream | 8 |
| count-sum/g1000000-r1 | correct | no complete pool-effect stream | 8 |
| count-sum/g1000000-r2 | correct | no complete pool-effect stream | 8 |
| count-sum/g1000000-r3 | correct | no complete pool-effect stream | 8 |
| count-sum/g16000000-r1 | correct | no complete pool-effect stream | 8 |
| count-sum/g16000000-r2 | correct | no complete pool-effect stream | 8 |
| count-sum/g16000000-r3 | correct | no complete pool-effect stream | 8 |
| count-sum/g2000000-r1 | correct | no complete pool-effect stream | 8 |
| count-sum/g2000000-r2 | correct | no complete pool-effect stream | 8 |
| count-sum/g2000000-r3 | correct | no complete pool-effect stream | 8 |
| count-sum/g8000000-r1 | correct | no complete pool-effect stream | 8 |
| count-sum/g8000000-r2 | correct | no complete pool-effect stream | 8 |
| count-sum/g8000000-r3 | correct | no complete pool-effect stream | 8 |
| gap-raw.tar.gz:final-host-10000-32-count-1.log | correct | no complete pool-effect stream | 0 |
| gap-raw.tar.gz:final-host-10000-32-count-2.log | correct | no complete pool-effect stream | 0 |
| gap-raw.tar.gz:final-host-10000-32-count-3.log | correct | no complete pool-effect stream | 0 |
| gap-raw.tar.gz:final-host-10000-32-distinct_payload-1.log | correct | no complete pool-effect stream | 0 |
| gap-raw.tar.gz:final-host-10000-32-distinct_payload-2.log | correct | no complete pool-effect stream | 0 |
| gap-raw.tar.gz:final-host-10000-32-distinct_payload-3.log | correct | no complete pool-effect stream | 0 |
| gap-raw.tar.gz:final-host-10000-32-ordered_projection-1.log | correct | no complete pool-effect stream | 0 |
| gap-raw.tar.gz:final-host-10000-32-ordered_projection-2.log | correct | no complete pool-effect stream | 0 |
| gap-raw.tar.gz:final-host-10000-32-ordered_projection-3.log | correct | no complete pool-effect stream | 0 |
| gap-raw.tar.gz:final-host-10000-512-count-1.log | correct | no complete pool-effect stream | 0 |
| gap-raw.tar.gz:final-host-10000-512-count-2.log | correct | no complete pool-effect stream | 0 |
| gap-raw.tar.gz:final-host-10000-512-count-3.log | correct | no complete pool-effect stream | 0 |
| gap-raw.tar.gz:final-host-10000-512-distinct_payload-1.log | correct | no complete pool-effect stream | 0 |
| gap-raw.tar.gz:final-host-10000-512-distinct_payload-2.log | correct | no complete pool-effect stream | 0 |
| gap-raw.tar.gz:final-host-10000-512-distinct_payload-3.log | correct | no complete pool-effect stream | 0 |
| gap-raw.tar.gz:final-host-10000-512-ordered_projection-1.log | correct | no complete pool-effect stream | 0 |
| gap-raw.tar.gz:final-host-10000-512-ordered_projection-2.log | correct | no complete pool-effect stream | 0 |
| gap-raw.tar.gz:final-host-10000-512-ordered_projection-3.log | correct | no complete pool-effect stream | 0 |
| gap-raw.tar.gz:final-host-200000-32-count-1.log | correct | no complete pool-effect stream | 0 |
| gap-raw.tar.gz:final-host-200000-32-count-2.log | correct | no complete pool-effect stream | 0 |
| gap-raw.tar.gz:final-host-200000-32-count-3.log | correct | no complete pool-effect stream | 0 |
| gap-raw.tar.gz:final-host-200000-32-distinct_payload-1.log | correct | no complete pool-effect stream | 0 |
| gap-raw.tar.gz:final-host-200000-32-distinct_payload-2.log | correct | no complete pool-effect stream | 0 |
| gap-raw.tar.gz:final-host-200000-32-distinct_payload-3.log | correct | no complete pool-effect stream | 0 |
| gap-raw.tar.gz:final-host-200000-32-ordered_projection-1.log | correct | no complete pool-effect stream | 0 |
| gap-raw.tar.gz:final-host-200000-32-ordered_projection-2.log | correct | no complete pool-effect stream | 0 |
| gap-raw.tar.gz:final-host-200000-32-ordered_projection-3.log | correct | no complete pool-effect stream | 0 |
| gap-raw.tar.gz:final-host-200000-512-count-1.log | correct | no complete pool-effect stream | 0 |
| gap-raw.tar.gz:final-host-200000-512-count-2.log | correct | no complete pool-effect stream | 0 |
| gap-raw.tar.gz:final-host-200000-512-count-3.log | correct | no complete pool-effect stream | 0 |
| gap-raw.tar.gz:final-host-200000-512-distinct_payload-1.log | correct | no complete pool-effect stream | 0 |
| gap-raw.tar.gz:final-host-200000-512-distinct_payload-2.log | correct | no complete pool-effect stream | 0 |
| gap-raw.tar.gz:final-host-200000-512-distinct_payload-3.log | correct | no complete pool-effect stream | 0 |
| gap-raw.tar.gz:final-host-200000-512-ordered_projection-1.log | correct | no complete pool-effect stream | 0 |
| gap-raw.tar.gz:final-host-200000-512-ordered_projection-2.log | correct | no complete pool-effect stream | 0 |
| gap-raw.tar.gz:final-host-200000-512-ordered_projection-3.log | correct | no complete pool-effect stream | 0 |
| gap-raw.tar.gz:final-host-50000-32-count-1.log | correct | no complete pool-effect stream | 0 |
| gap-raw.tar.gz:final-host-50000-32-count-2.log | correct | no complete pool-effect stream | 0 |
| gap-raw.tar.gz:final-host-50000-32-count-3.log | correct | no complete pool-effect stream | 0 |
| gap-raw.tar.gz:final-host-50000-32-distinct_payload-1.log | correct | no complete pool-effect stream | 0 |
| gap-raw.tar.gz:final-host-50000-32-distinct_payload-2.log | correct | no complete pool-effect stream | 0 |
| gap-raw.tar.gz:final-host-50000-32-distinct_payload-3.log | correct | no complete pool-effect stream | 0 |
| gap-raw.tar.gz:final-host-50000-32-ordered_projection-1.log | correct | no complete pool-effect stream | 0 |
| gap-raw.tar.gz:final-host-50000-32-ordered_projection-2.log | correct | no complete pool-effect stream | 0 |
| gap-raw.tar.gz:final-host-50000-32-ordered_projection-3.log | correct | no complete pool-effect stream | 0 |
| gap-raw.tar.gz:final-host-50000-512-count-1.log | correct | no complete pool-effect stream | 0 |
| gap-raw.tar.gz:final-host-50000-512-count-2.log | correct | no complete pool-effect stream | 0 |
| gap-raw.tar.gz:final-host-50000-512-count-3.log | correct | no complete pool-effect stream | 0 |
| gap-raw.tar.gz:final-host-50000-512-distinct_payload-1.log | correct | no complete pool-effect stream | 0 |
| gap-raw.tar.gz:final-host-50000-512-distinct_payload-2.log | correct | no complete pool-effect stream | 0 |
| gap-raw.tar.gz:final-host-50000-512-distinct_payload-3.log | correct | no complete pool-effect stream | 0 |
| gap-raw.tar.gz:final-host-50000-512-ordered_projection-1.log | correct | no complete pool-effect stream | 0 |
| gap-raw.tar.gz:final-host-50000-512-ordered_projection-2.log | correct | no complete pool-effect stream | 0 |
| gap-raw.tar.gz:final-host-50000-512-ordered_projection-3.log | correct | no complete pool-effect stream | 0 |
| gap-raw.tar.gz:final-probe-1000000-bounded-1.log | correct | no complete pool-effect stream | 8 |
| gap-raw.tar.gz:final-probe-1000000-bounded-2.log | correct | no complete pool-effect stream | 8 |
| gap-raw.tar.gz:final-probe-1000000-bounded-3.log | correct | no complete pool-effect stream | 8 |
| gap-raw.tar.gz:final-probe-1000000-large-1.log | correct | no complete pool-effect stream | 2 |
| gap-raw.tar.gz:final-probe-1000000-large-2.log | correct | no complete pool-effect stream | 2 |
| gap-raw.tar.gz:final-probe-1000000-large-3.log | correct | no complete pool-effect stream | 2 |
| gap-raw.tar.gz:final-probe-16000000-bounded-1.log | physical_refusal | no complete pool-effect stream | 8 |
| gap-raw.tar.gz:final-probe-16000000-bounded-2.log | physical_refusal | no complete pool-effect stream | 8 |
| gap-raw.tar.gz:final-probe-16000000-bounded-3.log | physical_refusal | no complete pool-effect stream | 8 |
| gap-raw.tar.gz:final-probe-16000000-large-1.log | unknown | no complete pool-effect stream | 1 |
| gap-raw.tar.gz:final-probe-16000000-large-2.log | unknown | no complete pool-effect stream | 1 |
| gap-raw.tar.gz:final-probe-16000000-large-3.log | unknown | no complete pool-effect stream | 1 |
| gap-raw.tar.gz:final-probe-250000-bounded-1.log | correct | no complete pool-effect stream | 8 |
| gap-raw.tar.gz:final-probe-250000-bounded-2.log | correct | no complete pool-effect stream | 8 |
| gap-raw.tar.gz:final-probe-250000-bounded-3.log | correct | no complete pool-effect stream | 8 |
| gap-raw.tar.gz:final-probe-250000-large-1.log | correct | no complete pool-effect stream | 2 |
| gap-raw.tar.gz:final-probe-250000-large-2.log | correct | no complete pool-effect stream | 2 |
| gap-raw.tar.gz:final-probe-250000-large-3.log | correct | no complete pool-effect stream | 2 |
| gap-raw.tar.gz:final-probe-4000000-bounded-1.log | correct | no complete pool-effect stream | 8 |
| gap-raw.tar.gz:final-probe-4000000-bounded-2.log | correct | no complete pool-effect stream | 8 |
| gap-raw.tar.gz:final-probe-4000000-bounded-3.log | correct | no complete pool-effect stream | 8 |
| gap-raw.tar.gz:final-probe-4000000-large-1.log | physical_refusal | no complete pool-effect stream | 2 |
| gap-raw.tar.gz:final-probe-4000000-large-2.log | physical_refusal | no complete pool-effect stream | 2 |
| gap-raw.tar.gz:final-probe-4000000-large-3.log | physical_refusal | no complete pool-effect stream | 2 |
| group-count-rerun | physical_refusal | no complete pool-effect stream | 8 |
| group-state-raw.tar.gz:groups-1000-1.log | correct | no complete pool-effect stream | 3 |
| group-state-raw.tar.gz:groups-1000-2.log | correct | no complete pool-effect stream | 3 |
| group-state-raw.tar.gz:groups-1000-3.log | correct | no complete pool-effect stream | 3 |
| group-state-raw.tar.gz:groups-100000-1.log | correct | no complete pool-effect stream | 8 |
| group-state-raw.tar.gz:groups-100000-2.log | correct | no complete pool-effect stream | 8 |
| group-state-raw.tar.gz:groups-100000-3.log | correct | no complete pool-effect stream | 8 |
| group-state-raw.tar.gz:groups-1000000-1.log | correct | no complete pool-effect stream | 8 |
| group-state-raw.tar.gz:groups-1000000-2.log | correct | no complete pool-effect stream | 8 |
| group-state-raw.tar.gz:groups-1000000-3.log | correct | no complete pool-effect stream | 8 |
| group-state-raw.tar.gz:groups-16000000-1.log | unknown | no complete pool-effect stream | 8 |
| group-state-raw.tar.gz:groups-16000000-2.log | physical_refusal | no complete pool-effect stream | 8 |
| group-state-raw.tar.gz:groups-16000000-3.log | unknown | malformed or incomplete; not salvaged | unknown |
| group-state-raw.tar.gz:owned-1048576-1.log | physical_refusal | no complete pool-effect stream | 4 |
| group-state-raw.tar.gz:owned-1048576-2.log | physical_refusal | no complete pool-effect stream | 4 |
| group-state-raw.tar.gz:owned-1048576-3.log | physical_refusal | no complete pool-effect stream | 4 |
| group-state-raw.tar.gz:owned-65536-1.log | physical_refusal | no complete pool-effect stream | 8 |
| group-state-raw.tar.gz:owned-65536-2.log | physical_refusal | no complete pool-effect stream | 8 |
| group-state-raw.tar.gz:owned-65536-3.log | physical_refusal | no complete pool-effect stream | 8 |
| group-state-raw.tar.gz:owned-8192-1.log | physical_refusal | no complete pool-effect stream | 8 |
| group-state-raw.tar.gz:owned-8192-2.log | physical_refusal | no complete pool-effect stream | 8 |
| group-state-raw.tar.gz:owned-8192-3.log | physical_refusal | no complete pool-effect stream | 8 |
| no-spill-repeats/run-2 | correct | no complete pool-effect stream | 8 |
| no-spill-repeats/run-3 | correct | no complete pool-effect stream | 8 |
| no-spill | correct | no complete pool-effect stream | 8 |
| scale/g1000000-r1 | correct | no complete pool-effect stream | 8 |
| scale/g1000000-r2 | correct | no complete pool-effect stream | 8 |
| scale/g1000000-r3 | correct | no complete pool-effect stream | 8 |
| scale/g16000000-r1 | correct | no complete pool-effect stream | 8 |
| scale/g16000000-r2 | correct | no complete pool-effect stream | 8 |
| scale/g16000000-r3 | correct | no complete pool-effect stream | 8 |
| scale/g2000000-r1 | correct | no complete pool-effect stream | 8 |
| scale/g2000000-r2 | correct | no complete pool-effect stream | 8 |
| scale/g2000000-r3 | correct | no complete pool-effect stream | 8 |
| scale/g8000000-r1 | correct | no complete pool-effect stream | 8 |
| scale/g8000000-r2 | correct | no complete pool-effect stream | 8 |
| scale/g8000000-r3 | correct | no complete pool-effect stream | 8 |
| string-key/a-g1000000-r1 | correct | no complete pool-effect stream | 8 |
| string-key/a-g1000000-r2 | correct | no complete pool-effect stream | 8 |
| string-key/a-g1000000-r3 | correct | no complete pool-effect stream | 8 |
| string-key/a-g16000000-r1 | correct | no complete pool-effect stream | 8 |
| string-key/a-g16000000-r2 | correct | no complete pool-effect stream | 8 |
| string-key/a-g16000000-r3 | correct | no complete pool-effect stream | 8 |
| string-key/a-g2000000-r1 | correct | no complete pool-effect stream | 8 |
| string-key/a-g2000000-r2 | correct | no complete pool-effect stream | 8 |
| string-key/a-g2000000-r3 | correct | no complete pool-effect stream | 8 |
| string-key/a-g8000000-r1 | correct | no complete pool-effect stream | 8 |
| string-key/a-g8000000-r2 | correct | no complete pool-effect stream | 8 |
| string-key/a-g8000000-r3 | correct | no complete pool-effect stream | 8 |
| string-key/b-g1000000-r1 | correct | no complete pool-effect stream | 8 |
| string-key/b-g1000000-r2 | correct | no complete pool-effect stream | 8 |
| string-key/b-g1000000-r3 | correct | no complete pool-effect stream | 8 |
| string-key/b-g16000000-r1 | physical_refusal | no complete pool-effect stream | 8 |
| string-key/b-g16000000-r2 | physical_refusal | no complete pool-effect stream | 8 |
| string-key/b-g16000000-r3 | physical_refusal | no complete pool-effect stream | 8 |
| string-key/b-g2000000-r1 | correct | no complete pool-effect stream | 8 |
| string-key/b-g2000000-r2 | correct | no complete pool-effect stream | 8 |
| string-key/b-g2000000-r3 | correct | no complete pool-effect stream | 8 |
| string-key/b-g8000000-r1 | correct | no complete pool-effect stream | 8 |
| string-key/b-g8000000-r2 | correct | no complete pool-effect stream | 8 |
| string-key/b-g8000000-r3 | correct | no complete pool-effect stream | 8 |
| string-key/control-r1 | correct | no complete pool-effect stream | 8 |
| string-key/control-r2 | correct | no complete pool-effect stream | 8 |
| string-key/control-r3 | correct | no complete pool-effect stream | 8 |

## Exclusions

- `docs/evidence/count-sum/tiny/stdout.log`: no memory samples.
- `docs/evidence/string-key/tiny-a/stdout.log`: no memory samples.
- `docs/evidence/string-key/tiny-b/stdout.log`: no memory samples.
- `docs/evidence/gap-raw.tar.gz:named-known-failure.log`: no memory samples.

Archive build/environment logs and deliberate parser-fault fixtures are not query attempts. Combined analysis files duplicate canonical traces and are not counted again. The excluded named-failure test is preserved, not silently skipped as a passed replay.

## What is still unknown

No exact numerical replay of the current guard is possible without its call-time observation and validity state. Older traces lack complete calls. Registration callbacks do not prove retirement. No value of s or physical margin was established here. Factors are source-derived leading-event ratios, not certified all-times whole-process bounds. Peak overcharge does not imply coverage at every earlier instant. A real policy can change scheduling and execution; passing this recorded path is not a new run.

## Coverage finding

The factor-only s=0 benchmark is exceeded beyond counter bounds in 39 of 39 instrumented traces. The largest point excess is 1434412 bytes at stdout line 11 in `program-stage1/teardown-string-varying-g8000000-r3`. This contradicts an all-times bound on **whole-process growth H** using that factor alone. It does not refute the conditional Lean theorem or establish the aggregate's isolated debt. Startup/process slack remains a required, unproved input.
