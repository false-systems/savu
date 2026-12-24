# Savu research index

[Overview](../README.md) · [Reproduction](reproduction.md) · [Verification](verification.md) · [Open questions](roadmap.md)

Start with the question closest to your workload. The links lead to the
original studies, including controls, incomplete observations and failed
predictions. Reports describe the code and environment they tested.
The [programme log](program-log.md) and [design record](admission-design.md)
preserve earlier decisions. Use the [integration guide](integration.md)
for the current library. See also the [host design](memory-admission.md)
and [pressure proof assumptions](pressure-verification.md).

## Can one real query be admitted before it starts?

ClickBench q0 counts rows in one Parquet file. Its [planning study](clickbench-q0-parquet-audit.md)
and [saved plans](clickbench-q0-plan.json) distinguish the statistics-enabled
literal plan from the statistics-disabled scan. Only the latter ran in
the [whole-query experiment](q0-result.md). The three successful attempts
leave twelve of the ledger's 23 entries classified as missing.

| Question | Record |
| --- | --- |
| Who owns each allocation? | [Scan audit](q0-scan-audit.md), [ledger](q0-ledger.md), [ledger template](whole-query-ledger-template.md) |
| What was fixed before execution? | [Preflight](q0-native-preflight.md), [frozen schedule](q0-native-schedule.md), [manifest](evidence/q0-native/freeze.sha256) |
| How long do the footer reads overlap? | [Separate decoder study](q0-metadata-result.md), [replay](../experiments/q0-metadata/README.md) |
| Can input order affect admission elsewhere? | [DataFusion release and main comparison](datafusion.md#the-same-query-at-two-revisions), [standalone SQL test](../experiments/df-reservations/README.md) |

### What if two queries share a pool?

The [paired-query study](df-paired-result.md) compares serial execution,
a peer holding a real grant, and two freely competing sessions.
[Reproduce the matrix](../experiments/df-reservations/paired.md) or
[inspect the archived outcomes](evidence/df-paired/summary.json).

The [three K3s admission cycles](df-admission-result.md) compare direct
competition, queuing by isolated peak and a host that waits on Savu ledger
decisions. [Replay the measurements](../experiments/df-admission/README.md).

The [IOx per-query pool study](evidence/iox-pool/README.md) tests how a
fixed allowance protects a small request and limits a larger query
when its peer is idle. The [55.2.0 port](evidence/iox-pool/results.csv)
and [InfluxDB fork](evidence/iox-pool/fork.csv) have different cutoffs.
[Replay both builds](../experiments/iox-pool/README.md) or see the
[remaining questions](roadmap.md#can-an-idle-query-lend-its-allowance).

The [lending study](df-lending-result.md) compares a fixed allowance,
direct sharing, a forecast queue and a Savu host with a recall deadline.
A [second queue](evidence/df-lending/checked.json) checked each increase
and kept every protected promise. Lending avoided some retries and
missed nine promises per run. [Reproduce both runs](../experiments/df-lending/README.md).

## Where does the memory go?

| Question | Studies |
| --- | --- |
| Can a guarded query still run out of memory? | [Pressure audit](pressure-audit.md), [gap in plain language](gap-explained.md), [measurements and failed acceptance case](gap-report.md) |
| What does the demonstration establish? | [Runnable fixture](flight-control.md), [validation report](flight-control-results.md) |
| Which allocations appear before a reservation? | [Group state](group-state-report.md), [batch bounds](batch-bound-report.md), [group count rerun](group-count-rerun.md), [aggregate audit](aggregate-bound-audit.md) |
| What changes at ownership transitions? | [Handoff gap](handoff-gap-check.md), [relative steps](relative-step-check.md), [release ordering](release-ordering-audit.md) |
| Can common workloads be bounded in advance? | [Coverage map](coverage-map.md), [classification rules](coverage-map-rules.md), [candidate plans](coverage-map-plans/candidates.md), [first query selection](first-query-candidates.md) |
| What does upstream already track? | [DataFusion and Arrow brief](datafusion.md), [earlier source review](upstream-memory.md) |

## From a plan to a prediction

The contract studies separate a bound derived before execution from a fit
to recorded measurements. An accurate peak in one account can coexist
with a missed bound in another.

- [Contract procedure](contract-procedure.md), [model explanation](contract-model-explained.md),
  [first report](contract-model-report.md), [revised model](contract-model-v2-report.md)
  and [recovery choices](recover-model-choices.md).
- [Replay method](replay-method.md) and [result](replay-result.md).
  The [boundary map](boundary-map.md) and [operator audit](operator-audit-round-2.md)
  identify unaccounted work.

| Series | Before measurement | Results |
| --- | --- | --- |
| No spill | [Prediction](no-spill-prediction.md) | [First run](no-spill-result.md), [repeats](no-spill-repeats.md) |
| Scale | [Prediction](scale-prediction.md) | [Scale test](scale-prediction-result.md) |
| COUNT and SUM | [Derivation](count-sum-derivation.md), [prediction](count-sum-prediction.md) | [Result](count-sum-result.md) |
| String keys | [Derivation](string-key-derivation.md), [prediction](string-key-prediction.md) | [Result](string-key-result.md), [post-mortem](string-key-post-mortem.md) |
| Teardown | [Derivation](teardown-derivation.md), [prediction](teardown-prediction.md) | [Result](teardown-result.md) |
| Retained queries | [Plan](experimental-admission-plan.md), [prediction](experimental-admission-prediction.md) | [Result](experimental-admission-result.md), [retirement design](experimental-retirement-design.md) |
| Input consumer | [Derivation](input-consumer-derivation.md), [prediction](input-consumer-prediction.md) | [Result](input-consumer-result.md) |
| Operator boundaries, first round | [Derivation](boundary-round-1-derivation.md), [prediction](boundary-round-1-prediction.md) | [Result](boundary-round-1-result.md) |
| Operator boundaries, second round | [Derivation](boundary-round-2-derivation.md), [prediction](boundary-round-2-prediction.md) | [Result](boundary-round-2-result.md) |

Plan-specific datasheets cover [integer COUNT](datasheets/int64-count.md),
[integer COUNT and SUM](datasheets/int64-count-sum.md), [fixed-width UTF-8 keys](datasheets/utf8-fixed-count.md)
and [varying UTF-8 keys](datasheets/utf8-varying-count.md).
Check the restrictions on input and physical plan before applying one.

## Admission and query memory

The [query memory roadmap](query-memory-roadmap.md) records the first
forecast miss and the reasoning behind the next studies. See the
[initial predictor](../experiments/query-predictor/README.md) and
[second series](../experiments/query-predictor-round2/README.md) for methods.

| Stage | What to compare |
| --- | --- |
| Input and aggregation | [Forecast and holdout miss](query-predictor-result.md), [batch ownership](query-ownership-result.md), [group arrival](query-growth-result.md), [table replacement on duplicate lookup](query-overlap-result.md) |
| Before SQL and at handoff | [Enforced estimate](query-enforcement-result.md) and [two threads competing for one grant](query-handoff-result.md) |
| Allocator and worker choice | [Thread placement](query-retention-result.md), [one arena](query-arenas-result.md), [parallel throughput](query-parallel-result.md) |
| Longer runs | [Sustained pairs](query-sustained-result.md) and [repeat](query-sustained-repeat-result.md) capture crossings after the initial pairs fit. |
| Changes of query size | [Burst position](query-burst-position-result.md), [burst length](query-burst-length-result.md) and [one large worker](query-single-worker-result.md) |
| When replies stay live | [Release order](query-release-order-result.md), [three-size repeat](query-release-repeat-result.md), [execution phases](query-execution-phases-result.md) and [holding work](query-work-hold-result.md) |
| Forecasting the next wave | [Live allocation and cgroup forecasts](query-wave-result.md) diverged. The charge forecast failed its primary test. |

## Ahti experiments

The [first launcher](../experiments/ahti-local/README.md) prepares a
temporary instrumented Ahti server. Subsequent studies vary dispatch,
measurement and competing workloads. Each report identifies its own
controls. Use comparisons within a study because builds and loads changed.

| Question | Reports in experimental order |
| --- | --- |
| What does observation cost? | [Local server](ahti-local-result.md), [plain comparison](ahti-compare-result.md), [counter and probes](ahti-counter-result.md), [release build](ahti-release-result.md), [sampling interval](ahti-interval-result.md), [adaptive sampling](ahti-adaptive-result.md) |
| How does memory recover? | [Scale](ahti-scale-result.md), [repeated refusals](ahti-creep-result.md), [delay between queries](ahti-delay-result.md) |
| When should another query start? | [Admission](ahti-admit-result.md), [queue policies](ahti-queue-result.md), [allocator reuse](ahti-reuse-result.md), [size-only comparison](ahti-size-result.md) |

In the [reuse measurements](evidence/ahti-reuse/report.json), the combined
policy delivered 5.61 correct answers per second on heavy bursts versus
2.41 with the original guard. A single slot still beat the combined policy
in five of six matched blocks. The separate [size comparison](ahti-size-result.md)
tests whether the telemetry was needed with ample headroom.

## When another worker consumes memory

| Intervention | Reports |
| --- | --- |
| Add a second memory user | [Independent pressure](ahti-pressure-result.md), [shared guard](ahti-coop-result.md), [chunking](ahti-chunks-result.md) |
| Change who waits | [Fairness](ahti-fairness-result.md), [continuous demand](ahti-sustained-result.md) |
| Change the charge during execution | [Cache release](ahti-cache-result.md), [live refills](ahti-refill-result.md), [larger independent refills](ahti-margin-result.md) |
| Account for the writer | [Permits held until truncation](ahti-writer-result.md), [return after materialization](ahti-materialized-result.md), [allowances](ahti-allowance-result.md) |
| Use otherwise idle time | [Backfill](ahti-backfill-result.md), [mapping sizes](ahti-sizing-result.md), [wait policies](ahti-patience-result.md), [selective waiting](ahti-selective-result.md) |
| Revisit a stalled request | [Headroom replay](ahti-headroom-result.md), [progressive release](ahti-progressive-result.md), [size by deficit](ahti-deficit-result.md), [recheck after permit return](ahti-recheck-result.md) |

The final comparison varied the decision to release scratch. Both arms
retried SQL. The [library retry API](integration.md#rechecking-admission-after-a-permit-return)
is a subsequent implementation with separate Rust tests.
