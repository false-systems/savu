# What the memory measurements mean

**Savu is experimental cooperative admission. It is not an OOM shield.**
This session measured memory. It did not choose or implement a new design.

## The three numbers

DataFusion is a SQL engine embedded in an application process. An **operator**
is one step of a query. Examples are reading rows, sorting them and counting
groups. Operators pass data in **Arrow record batches**: groups of rows stored
as columns.

DataFusion's **memory pool** is a reservation ledger. Operators tell it how many
bytes they want to reserve. The pool can reject a fallible reservation request.
It does not intercept every allocation the process makes.

The **allocator** supplies memory to the program. The adversarial test measured Rust allocation
counts. The host test read jemalloc's own count
of allocated bytes. jemalloc is the host's memory allocator.

The third number is the cgroup's `memory.current`. It includes more than live
program allocations. File cache, kernel memory and pages retained by an
allocator can contribute too.

These numbers overlap. Do not add them together.

## The original measurements

The original experiment ran 26 configurations three times each on Linux. Every run had its own
memory-limited cgroup, with swap disabled. The harnesses were test binaries.
They did not install an allocator inside the Savu library.

The host tests used Ahti's real hot store, query engine and response encoder.
They ran existing count, distinct-payload-count and sorted-output queries.
There were 10,000, 50,000 or 200,000 records. Payload padding was 32 or 512 bytes.
All 54 host runs completed and passed the harness's row-count checks. The count
queries also returned the expected count. These were not full server-load tests.

The other 24 runs used the guarded adversarial query. It groups unique integer
keys and counts each group. There were four input sizes. Each size ran both as
one large batch and as smaller batches. Fifteen runs completed with the expected
row count. Six returned a controlled pressure error. Three were OOM-killed.

The [full report](gap-report.md) contains the byte table, every configuration,
the exact versions and links to the raw evidence.

## What the numbers show

The raw allocator-minus-pool gap is not all a query bug. The host owns stored
data before the query starts. That data contributes to allocator usage even
when the query pool is empty. The records therefore also kept a query-start baseline.

The count query's largest observed increase above that baseline was about
1.32 million bytes. With 512-byte padding, distinct-payload counting showed
increases of 13.5–16.6 million bytes at 10,000 rows. At 200,000 rows, the range
was 73.6–141.0 million bytes. Sorted output also showed larger increases with
more input. These observations are not a formula or a safe memory allowance.

The sixteen-million-row query in one batch was killed in all three runs.
Before death, its pool still reported only the admitted input reservation:
129,048,576 bytes. The largest observed allocator count was 537,165,476 bytes.
The largest observed gap was 408,116,900 bytes. These traces end at the kill.
They do not reveal the complete peak.

The same input in smaller batches returned a controlled error in all three
runs. That result does not establish that smaller batches prevent every OOM.

## Why the guard can be too late

The failing operator is a grouped hash aggregate.
The saved rerun names its newer implementation, `SingleHashAggregateStream`.
Earlier reports named the legacy `GroupedHashAggregateStream` too specifically.
The [source audit](aggregate-bound-audit.md) corrects that attribution.
Both keep a lookup table of groups and growable arrays of values and group indices.

In DataFusion 55.2.0, it processes a batch before updating its reservation.
The containers can grow during that processing. Savu sees the reservation
request only afterwards. In the failing runs, the process died before the
first query growth request reached Savu.

This matches the mechanism in upstream issue
[#13831](https://github.com/apache/datafusion/issues/13831). The full report
names the source files and lines. The experiment did not capture the precise allocation
stack at the kill. No duplicate issue was posted.

## What upstream already provides

The audit checked DataFusion 55.2.0 and the recorded current main revision.

PR #22626 added allocator auditing for SQL logic tests. It merged on 2 June
2026. PR #22860 reverted it on 10 June. It is not an allocator API available
to this pinned release. PR #22834 proposed an `OomGuard` example. It closed
without merging. The epic #22758 and proposal #22898 remain open.

Both checked revisions have `ArrowMemoryPool`. It connects Arrow buffer
accounting to DataFusion's pool. Its growth calls are infallible. That means
it does not supply the missing checked, before-allocation request.

## The batch-size experiment

The batch study first re-analyzed the 69 successful original runs. Their largest observed
gaps ranged from 7,973,436 to 414,836,752 bytes. The median was 53,287,845 bytes.
These numbers describe whole processes, not just the query.
Eight runs had a zero reservation at their largest gap.
Their percentages are undefined.
Among the other 61 runs, percentages ranged from 67.0% to 528,629,115.4%.
The median was 687.7%.
The [batch report](batch-bound-report.md) separates every configuration.

The old experiment did not isolate batching.
It changed both input batches and an execution setting.
That setting is a target row count for batches the engine creates.
It is not a hard limit on every input batch.
The new experiment changes only the input batches.
All other settings stay fixed at the single-batch baseline.

The runs used the same sixteen million unique integer keys.
They used the same grouping-and-counting query.
Each process had the same 512 MiB cgroup limit and no swap.
The pool and pressure settings were unchanged.
There were three runs at each input batch size.

- One batch of 16,000,000 rows: three OOM kills.
- Batches of 1,048,576 rows: three controlled refusals.
- Batches of 65,536 rows: three controlled refusals.
- Batches of 8,192 rows: three controlled refusals.

None of these twelve runs finished the query successfully.
The killed traces are partial.
Their observed gaps ranged from about 408 million to 689 million bytes.
They do not show the complete peaks.

The smaller-batch gaps were about 89 million, 70 million and 70 million bytes.
Making the last two batch sizes eight times smaller did not make the gap
eight times smaller.
Their small measured difference is below the counter's uncertainty.
Each refusal also stopped the query at a different point.

## A small view can retain a large buffer

An Arrow **slice** is a view into an existing column buffer.
It does not copy the data.
Our 8,192-row slice shows 65,536 bytes of integer values.
But it still keeps the original 128,000,000-byte input buffer alive.
Every slice shares that same buffer.
Do not count it once per slice.

The new table reports both visible bytes and retained buffer bytes.
It measures supplied input batches.
It does not measure every temporary batch or the largest output batch.
A row limit and a retained-memory limit are not interchangeable.

## Why the gap does not follow only batch size

**Aggregation** means combining rows into groups.
This query has one distinct group for each input row.
Its **hash table** maps keys to their group numbers.
The table remains alive across input batches.

DataFusion can enlarge that table while processing a batch.
A resize can briefly hold both the old table and its replacement.
That allocation follows accumulated groups, not just the current batch.
The array of counts also grows with the number of groups.

Other temporary arrays do follow the current input batch.
One records the group number for each row.
The reservation is updated after processing the batch.
A smaller batch reaches that check sooner.

The audit verified this order in DataFusion 55.2.0 source.
The killed runs logged no query reservation request.
The traces did not capture the exact allocation that caused each kill.
Not every measured gap byte can be attributed to a particular container.

Smaller batches changed this query from process kills to controlled errors.
That is useful evidence about this one query.
It is not evidence that batch size alone bounds its memory gap.
The old successful runs also had larger gaps as total groups increased,
even with the same 8,192-row batches.

## Why upstream reverted the accounting tests

**SQL logic tests** run SQL and check its results.
PR #22626 added allocator accounting checks to that test runner.
The revert discussion said those checks imposed a stronger rule than
DataFusion documented.
The pool intentionally counts selected operator memory.
It does not promise to count every allocation or every in-flight batch.

Maintainers wanted an agreed accounting contract.
They did not want unrelated tests to fail against an unstated rule.
That was not a finding that memory gaps are harmless.

The `OomGuard` review raised a different question.
The wrapper acted at the allocator, not at DataFusion's pool.
The reviewer suggested placing that generic work in a standalone crate.
The visible closing discussion did not establish its safety.
The [technical report](batch-bound-report.md#2-why-upstream-changed-course)
links the statements and separates them from our interpretation.

## Owned buffers and distinct groups

The next experiment gave each input batch its own buffer.
A **deep copy** copies the values into a separate allocation.
The harness checked that no two batch buffers overlapped.
It also checked that none overlapped the original buffer.
Every copied value had to match the original.
The original array and its reservation were dropped before the query.

All input batches were still loaded at once.
Together they still held 128 million bytes of values.
This tested ownership, not streaming.

The owned batches contained 1,048,576, 65,536 or 8,192 rows.
Each size ran three times.
All nine queries returned controlled refusals.
None was OOM-killed.
The gaps were about 89.3, 70.0 and 70.2 million bytes.
Removing shared backing buffers did not remove the large gap.

The next experiment fixed owned batches at 8,192 rows.
It kept sixteen million total rows.
Only the number of distinct keys changed.
This number is called **group cardinality**.
The key was the row number modulo the requested group count.

The results were:

- 1,000 groups: three successful queries; the measured gap was near zero,
  within the counter's uncertainty.
- 100,000 groups: three successful queries; gap 2,148,659 bytes, or 1.64%.
- 1,000,000 groups: three successful queries; gap 35,080,422 bytes, or 21.36%.
- 16,000,000 groups: three controlled refusals. Two valid summaries show
  a gap of 70,207,750 bytes, or 35.22%. The third summary is blocked.

Each successful query passed a check of every returned key and count.
The high-cardinality queries did not finish.
Their gaps do not represent sixteen million groups all held at once.

## A reporting limit, not a missing-data guess

One trace contains two JSON records interleaved across stdout and stderr.
The parser rejects that record.
The raw outcome says controlled refusal.
Its summary peaks and gap remain unknown.
The trace was not repaired. The run was not replaced. No guessed numbers were inserted.
Experiment work stopped at this reporting block.
All 21 raw logs are preserved.

There is another observation limit.
The hash table's **capacity** is the number of entries it can hold before growth.
That capacity is private inside DataFusion.
The inspected metrics do not expose it.
Our harness therefore cannot show whether a gap spike coincided with a resize.
A rise in pool reservations is not a capacity measurement.

The valid measurements support an effect of group count at fixed batch size.
They do not prove an exact growth rule or identify every allocation.
Neither bytes nor percentages stayed constant.
A descriptive comparison on the eleven valid cardinality summaries gives
a smaller prediction error for a fixed percentage than for fixed bytes.
Both errors are large.
That comparison is not a memory allowance or an admission rule.

The [group-state report](group-state-report.md) contains both per-run tables,
the ownership checks, the missing record, upstream reasons and source limits.

## The separate rerun

A later [rerun](group-count-rerun.md) supplied a third valid observation.
It used the same measured program and the same high-cardinality settings.
It returned a controlled refusal.
Its largest sampled gap was 70,207,648 bytes.
The earlier maximum remains 70,207,750 bytes.
The damaged original trace is still damaged.
It was not repaired or silently replaced.

## What releasing a reservation means

The next two audits read source only.
They did not run another query.
They inspected the exact DataFusion 55.2.0 code used by this checkout.
The [release audit](release-ordering-audit.md) separates source facts from
deductions and gives file, function and line references.

A **reservation** is a promise recorded in the memory pool.
Reducing it does not free a buffer.
Moving part of it to another reservation of the same consumer does not
reduce the pool total either.

The contract calls the allowed undeclared memory a **step**.
A release is valid if memory still held fits within the remaining
reservation plus that step.
Releasing before freeing is not automatically a violation.
There might be enough unused reservation or step to cover the overlap.
The code's size estimates do not prove that this spare room exists.

The measured aggregate has several different release paths.
On its normal terminal error path, it destroys the group state first.
It then releases the reservation.
When the caller drops the stream mid-query, the field order is different.
The reservation is destroyed before the field that owns the group state.
The inference is that a step would need to cover that still-live state during teardown.
It cannot cover only the latest increase in the table.
Removing the consumer's registration while it still owns bytes also needs
a separate check against the contract's retirement rule.

Output has another lifetime.
This aggregate builds a result for all groups, then returns slices of it.
The last slice can keep the whole result buffer alive.
The aggregate lowers its reservation to zero before returning that slice.
At that point the step must cover the retained output still owned locally.

After the batch leaves the aggregate, somebody else holds it.
The harness collects results without reserving memory for them.
In the contract these result bytes become **background charge**:
memory with no reserving consumer responsible for it.
The margin must cover that charge.
Moving an object between functions does not make its bytes disappear.

Sort and hash join have their own overlaps.
A sort can release its batch reservation before writing those batches to disk.
A join can retain a shared reference to its lookup table after releasing
the table's reservation.
The audit lists these sites separately.
It does not label every release as unsafe, or every operator as step zero.

## What the source says about a bound

An **accumulator** stores an aggregate's state.
For COUNT it is one counter per group.
Other accumulators can keep many values for one group.
For example, ARRAY_AGG builds a list and can retain input across many batches.
Bounding the number of groups does not bound that list.

The [bound audit](aggregate-bound-audit.md) derives a narrow result.
For this integer-key hash table, the allocation includes empty buckets and
control bytes that its reported size does not fully count.
During growth, the old and new tables coexist while entries are copied.
That overlap depends on accumulated table capacity.
It is not determined by the latest input batch alone.

The report also gives a conservative bound for four containers:
the lookup table, keys, counters and per-row group numbers.
It requires caps on groups and batch rows, fixed integer keys, COUNT,
a specified toolchain and no spilling.
It includes output transfer and cancellation.
It is not a complete bound for all memory the operator owns.
Expression work, metadata and other lifetimes still need justified bounds.
Those unknown terms are not assumed to be zero.

There is a useful lower bound from output alone.
Sixteen million groups need sixteen million keys and counters.
Each uses eight bytes.
A completed result therefore holds at least 256,000,000 value bytes.
The last output release can leave those bytes alive at zero reservation.
The refused runs never reached that completed result.
This is a deduction from source, not a newly measured peak.

No observed number refutes the narrow container calculation.
That does not validate a full contract.
Our samples cover the process, not just those containers.
They can miss short peaks.
The largest measured 70.2 MB gap remains a candidate, not a lifetime guarantee.
The unrestricted aggregate is not certified as a bounded consumer.

## Checking handoff in the saved traces

The handoff check examined the nine completed group-count runs again.
It used only the saved traces.
No new query ran.
The [handoff check](handoff-gap-check.md) reports every run separately.

There are three different moments to distinguish.
**Birth** is when new query state is allocated or grows before it is declared.
**Handoff** is when a live result passes to another holder and its producer
releases the reservation.
**Teardown** is when held state or results are destroyed.
A large gap at one moment does not tell us the gap at the others.

The harness collects the whole result and keeps it alive.
It takes one final memory sample after collection.
It stops sampling before checking and dropping the result.
So these traces can show held results after handoff.
They cannot show result teardown.

The pool does not fall to zero.
The input still has a reservation of 129,048,576 bytes.
Every completed run ends at that input-only floor.
The aggregate has no additional reservation then.

The analysis subtracted each run's own pre-query allocator reading.
That reading already includes input data and much of the harness and runtime.
The subtraction measures the process's net change.
It does not isolate the result's bytes.

At the final sample, all three 100,000-group runs retain
2,110,695 bytes above baseline.
All three million-group runs retain 16,790,760 bytes above baseline.
Those figures exceed the predicted 1.6 million and 16 million bytes.
They still exceed them after allowing for the recorded counter uncertainty.
Together with the known held result, this supports the handoff gap.
Not every extra byte can be attributed to the result alone.

The 1,000-group case does not give a clean numeric answer.
All three final readings show 15,472 bytes above baseline.
That is 528 bytes below the 16,000-byte prediction.
The literal prediction for that reported difference fails.
But the difference has a conservative counter uncertainty of 196,608 bytes.
Other process allocations can also disappear between samples.
These readings therefore do not refute the result's physical size.
They cannot resolve such a small result reliably.

The earlier 2.15 MB and 35.08 MB candidate gaps happened much earlier.
The pool increased again after those samples.
The inference is that they belong to active aggregation and growth: the birth side.
They did not measure handoff or teardown.
The final raw allocator-minus-pool gaps were about 1.72 MB and 16.40 MB instead.
Those raw gaps differ from the baseline-subtracted figures above.
The report keeps both definitions explicit.

## Checking the factor of two

The relative-step check examined every saved sample, not just the largest gaps.
No new diagnostic query ran.
The [relative-step report](relative-step-check.md) gives each run separately.
The separately authorized repository checks ran ordinary tests.
Their output is not used as new memory evidence here.

Call the allocator's increase above its starting reading **H**.
This is growth of the whole process, not just the grouping operator.
Call the pool's increase above its starting reading **R**.
The input reservation remains in place, so R can be zero while the pool is not.
Call the largest R seen so far **Rpeak**.
It remembers earlier reservations even after they have been released.
It does not reserve those bytes again.

The proposed rule was H at most twice Rpeak plus about 279,000 bytes.
It fails in the saved traces.
One million-group run has H=661,174 while Rpeak is still zero.
That is an early startup sample, not output handoff.
The excess is larger than the recorded counter uncertainty of 196,608 bytes.
Smaller excesses within that uncertainty are undecided, not clear failures.

For the nine completed runs and three valid refused runs, an offset of
661,174 bytes covers every recorded point value.
An offset of 857,782 covers their counter upper bounds too.
Those numbers were fitted after reading the traces.
Neither is a promise about future runs or the time between samples.

All six saved single-batch kill traces have R=0 at every sample.
The largest recorded H among them is 690,063,620 bytes.
Their traces are partial. That number is not a complete-run peak.
Including them needs that much fitted offset, not about 279,000 bytes.
The small-offset rule does not extend to those inputs.

The ratio also changes during a run.
In the million-group runs it approaches two several times and falls again.
The longest sampled spans near two last about 108–110 milliseconds.
Earlier ratios can be higher because the reservation is small.
At the end, R becomes zero while the full result is still alive.
That is handoff, not result teardown.

The source gives a possible reason for the growth pattern.
A **hash table** is the lookup structure used to find a group from its key.
During a resize, both the old and new table stay alive while entries move.
The pool still holds the previous batch's reservation then.
That reservation includes extra room for sorting before writing data to disk.
Under stated capacity assumptions, adding these terms produces a factor of two.
The saved samples fit that arithmetic at the two selected growth points.
But they do not record table capacities or resize events.
The explanation is inferred, not a measured instruction trace.

The source does not establish a factor-two bound.
Disabling disk spill changes the arithmetic.
Larger batches, variable-length keys and different aggregate functions can
change it too. Other process growth is not bounded by that calculation.
The report does not choose an admission design.

## One prediction tested on a new run

The next experiment made a prediction before running the query again.
The [prediction file](no-spill-prediction.md) was committed and pushed first.
It kept the million groups and sixteen million input rows.
It kept the same owned batches, memory limit, pool and query.
Only temporary files were disabled.
This removes the extra reservation for sorting before disk spill.

The prediction was 31,522,816 bytes of reservation growth at the largest
pre-release gap. The ratio band was fixed at 2.23 to 2.25.
The rule for choosing that sample did not look for those numbers.

The first session made exactly one run.
It completed and its output keys and counts were checked.
The selected reservation growth was exactly 31,522,816 bytes.
Whole-process allocator growth was 70,520,191 bytes.
Their ratio was 2.2371.
Allowing for the recorded counter uncertainty gives 2.2309 to 2.2434.
That entire interval fits the band fixed in advance.
The [result report](no-spill-result.md) preserves the raw trace and comparison.

This supports the prediction at that growth point.
It does not prove a ratio bound for the whole run.
An earlier startup sample had a ratio of about 3.09.
At the end, the result remained alive after its reservation was released.
The trace still does not record hash-table resize events directly.
No admission design was changed or selected.

Two more attempts followed at the user's request.
The rebuilt binary matched the first run's hash exactly.
The settings, sample-selection rule and prediction band did not change.
Both repeats completed with their output checks passing.
Each selected sample again had reservation growth of 31,522,816 bytes
and whole-process allocator growth of 70,520,191 bytes.
Each ratio was 2.2371, with counter interval 2.2309 to 2.2434.
The [repeat report](no-spill-repeats.md) lists all three runs separately.
That is three supporting attempts out of three under this setup.
It supports repeatability here, not a guarantee for other inputs or future runs.

## Predicting larger group counts before running them

The next series recorded the larger-size predictions before making any run.
They were committed and pushed first.
The rule for choosing the sample to judge was also frozen.
That rule does not search for the predicted reservation.
It chooses the first largest gap before the pool first reports a decrease.

There were three attempts at each size, as requested.
The machine had enough available memory for 16 million groups.
The smaller fallback was not used.
All runs used a 4 GiB cgroup limit and a 3 GiB pool limit.
The guard kept a 64 MiB margin. The timeout was 300 seconds.
The input still had 16 million rows in owned batches of 8,192 rows.
Temporary files stayed disabled.

All three 1-million-group controls passed at the raised limits.
Then all three attempts at each larger size passed too.
Each 2-million-group attempt reported reservation growth of 62,980,096 bytes.
Each 8-million-group attempt reported 251,723,776 bytes.
Each 16-million-group attempt reported 503,382,016 bytes.
Every value matched its prediction exactly.

H means the allocator's growth above its starting reading.
It covers the whole process, not just the query's grouping work.
Subtracting the predicted container bytes from H gives the remainder X.
At 2 and 8 million groups, X was 200,069 bytes in each attempt.
Its counter interval was 3,461 to 396,677 bytes.
At 16 million groups, X was 200,070 bytes in each attempt.
Its interval was 3,462 to 396,678 bytes.
Every interval fit wholly inside the range fixed in advance.
The ratio of H to reservation growth was about 2.2352, 2.2338 and 2.2336.
Those ratios describe the result. They were not the acceptance rule.

The result handoff at 16 million groups was also observed three times.
Handoff means the query has produced its result, but that result is still alive.
The pool had returned to its starting input reservation.
H was still 268,448,999 bytes in each attempt.
Even its lower counter bound, 268,252,391 bytes, exceeded the predicted
256,000,000-byte minimum.
This is whole-process growth while the result is held.
It is not a counter that isolates the result alone.

No later recorded sample had a larger gap in any of the twelve runs.
Short events between samples remain unknown.
The [scale result report](scale-prediction-result.md) gives one table per run.
It links the raw readings and the unchanged [prediction](scale-prediction.md).
These results support the arithmetic for this query and these settings.
They do not prove a general memory bound or OOM protection.
No admission design was changed or selected.

## A second query: count and sum

The second query groups by the same integer key.
It counts rows and also sums the key values in each group.
The input did not change.
An accumulator is the state used to compute an aggregate such as a count or sum.
The sum adds one vector of integer values.
It does not add a second grouping table.
It needs no null bitmap here.
A null bitmap records which values are missing.
This input has no missing values and no aggregate filter.

The pinned source was read before measuring this query.
The derivation and predictions were committed and pushed first.
Only one tiny correctness check ran beforehand, without memory sampling.
No earlier ratio or residual was used to predict the new numbers.
The earlier residual range was reused only as an explicitly measured tolerance.

The source predicts what happens when the grouping table doubles.
Let b be the number of table buckets before that growth.
A bucket is a slot used to find a group's stored state.
The predicted reservation growth is `38*b + 65,536` bytes.
The predicted container storage is `75*b + 65,552` bytes.
During growth, the old and new table storage coexist.
The pool has not yet been updated for the new table.
The source explains that order.
Whether a periodic sample catches it is still a judgment.

Three count-only controls passed first.
Then all twelve count-and-sum attempts supported the frozen predictions.
There were three attempts each at 1, 2, 8 and 16 million groups.
Every result was checked for correct keys, counts and sums.
There were no retries or changes to the settings.
The predicted largest reservations also matched exactly.

At 16 million groups, each attempt still held its full result at the end.
The pool had returned to its input baseline.
Whole-process allocator growth was still 402,668,270 bytes.
That exceeded the independently derived 384,000,000-byte minimum.
The source gives three eight-byte values per group for this output.
The earlier query's output size was not reused.

The cost comparison uses the new source-derived factor `75/38`.
Multiplying it by the largest reservation growth above baseline gives the charge.
That charge is compared with the largest sampled allocator growth above baseline.
Both readings exclude their starting values.
The allocator growth still covers the whole process, not just the aggregate.
No residual tolerance is added to the factor.
This is a recorded comparison, not a new admission design.
The charge was about 36.54% above sampled peak growth at 1 million groups.
It was about 36.69% above at 2 million and 36.80% above at 8 million.
At 16 million it was about 36.82% above, in every attempt.
The report retains that excess rather than tuning it away.

The [individual results](count-sum-result.md) preserve every attempt.
The [procedure record](contract-procedure.md) marks where judgment was needed.
Matching a second query shape tests the method more widely.
It does not establish a bound for every query.

## String keys: rebuilding the prediction

The next query still counts rows in each group.
Only the key type changes.
Utf8 is Arrow's ordinary variable-length text format.
It stores text bytes in one buffer.
It stores offsets in another buffer.
An offset marks where a string starts or ends in the byte buffer.
There is one extra offset at the end.

Case A uses a 16-byte decimal group number with leading zeros.
Case B adds zero through sixteen `x` bytes.
The number of added bytes is the group number modulo 17.
The input has no missing keys.
These are bounded-length test cases, not arbitrary text.

The storage calculation started again from the pinned source.
The integer table layout and its capacity pattern were not reused.
This key type selects a different key store.
Its table has 32-byte entries on the measured target.
The keys are too long for its eight-byte inline shortcut.
The store keeps separate key bytes, offsets and per-batch hashes.
It also needs group indexes and count values.
A group index tells an input row which count to update.

The source gives two different witness predictions.
The witness is the sample selected by the rule fixed before testing.
Let b be the table's bucket count before its last doubling.
For A, reservation growth is `56*b + 124,064` bytes.
Its named buffer storage is `127*b + 131,088` bytes.
For B, the two formulas are `72*b + 124,064` and `143*b + 131,088`.
These are conditional source predictions for these inputs and this build.
They do not predict every allocation in the process.

Ranges were kept where source could not give a point.
Reallocation means growing an existing buffer.
The allocator may grow it in place or move it.
Moving it can temporarily keep old and new storage alive together.
Those ranges were wide and labelled weak.
Even their upper ends were smaller than the predicted last table-growth gap.
The table growth explicitly keeps both tables alive during rehashing.
Rehashing places the existing groups in the larger table.
The pool update happens after the input batch has been processed.

The result takes ownership of the key and count buffers.
It does not shrink away their spare capacity on this path.
The report therefore recorded both logical output bytes and retained buffer capacity.
Whole-process allocator growth at the end cannot isolate either quantity.
The counter's error interval still matters.
A point just above a prediction does not establish support if its interval
also extends below that prediction.

The [frozen derivation](string-key-derivation.md) records a numerical alternative
for each main judgment call.
The [predictions](string-key-prediction.md) were pushed before sampling.
The [result report](string-key-result.md) preserves every attempt separately.
Only the earlier measured residual range was reused as a numerical tolerance.
No earlier ratio or residual point was used to make the new predictions fit.

Three integer-key controls passed first.
Then all twelve fixed-length attempts completed and supported the prediction.
The varying-length attempts did so at 1, 2 and 8 million groups.
There were three attempts at each size.
Each completed string run matched both predicted reservation peaks.
Each also passed the logical result-size minimum.
The stronger retained-capacity check remained undecided within counter error.

All three varying-length attempts at 16 million groups were refused.
They reached a sample that matched the predicted growth arithmetic.
But they did not produce a complete result.
Their full-run verdict is therefore undecided.
Their end samples show cleanup, not a result handoff.
No run was retried. No limits or settings were changed.
There were no process kills or timeouts.

The capacity check missed an admission condition.
The guard tracks outstanding promises as well as observed memory use.
It subtracts those promises and its margin from available cgroup headroom.
Fitting the expected buffers under 4 GiB does not prove that check will pass.
The [post-hoc note](string-key-post-mortem.md) records this omission separately.
The original derivation and predictions remain unchanged.

The hypothetical charge was about 49.84% to 49.99% above sampled peak growth
in the completed fixed-length attempts.
It was about 38.75% to 38.87% above in the completed varying-length attempts.
The individual tables preserve each observation. These are not averages.
There is no completed-query cost for the refused 16-million-group case.
Its prefix-only charge is close to its sampled prefix maximum within error.
That is not evidence of lower overhead for a completed query.

## Reading at release and watching destruction

A **pool-effect reading** records what the memory pool exposes.
A **callback** is the function invoked at that boundary.
It records grow, shrink, refused requests, registration and unregistration.
The allocator is read before the callback returns.
The counter still has an error bound. It counts the whole process.

Three limits matter.
A nonzero free appears as shrink.
A zero-byte free is **not observable**, never inferred.
The callback cannot identify whether free, shrink, resize or drop caused it.
The user accepted these limits before the measurement schedule began.

**Birth** is memory created before its commitment is recorded.
**Handoff** is memory passed to the next holder while it remains alive.
**Teardown** is the destruction of a result or unfinished query state.
The [Stage 1 report](teardown-result.md) separates these moments.
All 39 scheduled attempts ran once. None was refused, killed or retried.
Three controls passed. There were 24 teardown tests, six cancellations,
and six tests around one buffer-capacity boundary.

The result was held, then dropped.
The input was dropped next.
The query context and runtime were dropped last.
The observer stayed alive to read the counters.
That last reading is not a reading after the process died.

**Unregistration** means the last shared reservation handle has gone.
The pinned interface reports it, and the diagnostic records it.
It does not mean that every related buffer has gone.
At cancellation, allocator growth above baseline was 419500288 bytes for
integer COUNT and 922882240 bytes for varying strings.
Each value appeared in three runs at both shrink and unregistration.
Each has a 196608-byte error bound.
The query reservation was already zero.
These are whole-process changes, not exact aggregate-only counts.

Source explains the ordering.
The aggregate's reservation field is destroyed before its state field.
The state still owns buffers during the release callbacks.
Normal completion differs. It hands buffers to the result.
The result can keep them after the aggregate's reservation reaches zero.
The experiment names completion or cancellation as its intended path.
The callback does not supply that attribution.
No error-path cleanup test ran in this series.

A buffer's **capacity** includes spare allocated space.
All 33 completed results matched their predicted buffer capacities directly.
At 1048576 integer groups the result kept 16777216 bytes.
At 1048577 groups it kept 33554432 bytes.
Both values repeated three times. One extra group doubled the buffer capacity.
It did not double the logical result or establish a doubling of physical charge.

The net allocator fall after dropping a result was close to its buffer capacity.
Its error interval crossed the predicted minimum.
Those lower-bound tests remain undecided.
This does not contradict the separate direct capacity measurements.

Linux did not always report the same fall.
Freeing requested bytes and returning physical pages are different events.
Some windows ended without meeting the fixed settlement rule.
That means the window did not decide when charge settled.
It does not mean pages will never be returned.
Source did not predict physical release amounts or timing.
The report preserves each attempt, interval and observation window.

## What the datasheets promise

A **datasheet** lists one query shape's conditions, formulas and evidence.
There are four [sheets](datasheets/).
Each says which numbers came from source and which were only measured.
Each carries the three limits of pool-effect readings.
No new queries ran to write them.

A **growth factor** compares named storage at a table resize with its prior
reservation. It is not yet a bound on the whole process at every moment.
The unexplained residual still has no source-derived bound.
The physical pages kept after a free are also outside that arithmetic.
The sheets do not turn those unknowns into zero.

The [procedure's second version](contract-procedure.md) now starts by checking
which events the interface can expose. Its capacity check includes the
governor's outstanding promises. It keeps the previous execution record.
It says when to stop with “not predictable” instead of fitting a number.

## The new proof stopped at transfer

A **peak commitment** is the largest grant kept for a live unit of work.
A **factor** multiplies that commitment to cover memory not yet reported.
Different query shapes can have different factors.

The new model checked moving memory and the same number of commitment bytes
from one consumer to another. It kept both registered factors fixed.
That rule failed. Lean checked the [counterexample](contract-model-v2-report.md).

Take a one-byte limit.
The first consumer has factor one and a one-byte commitment.
The second has factor two and no commitment yet.
Moving the held byte and the one-byte commitment to the second consumer
changes the ledger charge from one byte to two.
The move is atomic. No byte is ownerless.
The ledger still exceeds the limit.
The receiver could then hold two bytes while obeying its own local rule.

The reverse direction shows the other risk.
Two bytes held under factor two and commitment one do not fit under factor
one with that same commitment.
Moving commitment bytes does not necessarily move equal memory coverage.

This does not show that every transfer design fails.
The contract must say what moves when the factors differ.
The agent did not add a new condition and call the original claim proved.
The program stopped at Stage 3, as required.
Stages 1 and 2 are complete. The guard comparison and Stage 4 have not run.
No production admission behavior was changed.

## Re-cover resolves the transfer failure

The user chose a new rule. A commitment never moves between consumers.
**Retain** keeps the memory charged to its giver.
**Re-cover** asks the receiver to cover the incoming bytes under its own rule.
Its peak rises by the smallest amount needed. A nonempty giver keeps its peak.
An empty giver can retire in the same atomic decision.
The final ledger must fit. Otherwise nothing changes and retain applies.

Factors remain fractions, such as 67/30.
The ledger rounds each charge upward to a whole byte.
The proof shows that rounding never charges less than the fraction.
It adds less than one byte per live consumer.
That small rounding allowance does not cover the unknown process residual.

The new [Lean model](contract-model-v2-report.md) proves authorization,
conditional safety, envelope preservation and the minimum receiver peak.
The old forward example is now refused.
The reverse example is granted with a receiver peak rise of two.
Retirement still needs zero holdings as a hypothesis.
An unregistration callback does not establish that fact.

The present guard has a different rule.
It subtracts observed use, margin and outstanding promises from the limit.
It can refuse a safe ledger grant because observed use overlaps those promises.
It can also grant raw bytes without covering the larger growth allowed by a factor.
The proof gives concrete examples of both directions.
It does not prove that real consumers obey the assumed envelope.
No production admission code changed.

## What cannot be concluded

Sampling targeted five milliseconds. Short bursts can be missed. The three
readings are sequential, not simultaneous. The Rust counter has a recorded
uncertainty bound. No numerical error bound is established for the jemalloc readings.

The table keeps separate peaks. Its gap uses readings from one sample, not
unrelated peaks. Percentages divide that gap by the reservation in that sample.
A zero reservation makes the percentage undefined. A tiny reservation can make
the percentage huge without showing a similarly huge increase caused by a query.

Cold-data queries, joins, concurrent server work and release performance have
not been measured here. No universal memory bound is established. Admission
logic, the adapter and Lean are unchanged. The claim remains experimental
cooperative admission, not OOM protection.
# Stage 4: what replay can and cannot decide

A **replay** applies a decision rule to events already recorded. It does not
run the query again. The analysis read 208 measured attempts. Only 39 contain
the full sequence of pool effects. Older logs print only a short prefix of
growth requests. A sampled total cannot reveal all the calls between samples.

Both ledger comparisons allow all recorded requests in those 39 traces.
Thirty-three queries completed. Six were deliberately cancelled. Passing a
cancelled prefix does not show that the query would later complete.

The present pressure guard uses a kernel reading at each decision. That
reading was not saved in the pool-effect trace. Its exact numerical decision
cannot be reconstructed. Its actual accepted pool effects can be reported.
The analysis keeps that distinction. Missing information stays unknown.

A **kept peak** is the largest commitment granted to a query so far. It does
not fall when an operator releases a reservation. That keeps coverage for
**handoff**, when output outlives its producer, and **teardown**, when state
still exists during destruction. Unregistration is not proof of destruction.

Keeping the peak does not solve **birth**. Birth is memory allocated before
its commitment exists. All 39 instrumented traces exceeded the factor-only
charge beyond counter uncertainty at some moment. The largest recorded excess
was 1,434,412 bytes, before the first query reservation in a varying-string
run. Its uncertainty was 196,608 bytes in either direction.

These figures count all process growth above the input baseline. They do not
isolate the aggregate. They do not measure the kernel's physical charge.
The old residual tolerance was tested at a later table-growth event. It is
not a proved allowance for startup or for every moment of a query.

The mathematical model has an extra allowance, called s, for such uncovered
memory. This analysis does not choose it. A measured maximum is not a guarantee
that a future run cannot exceed it. The proof still needs a valid bound.
Some process growth might instead belong to background memory covered by the
margin. The readings cannot decide that ownership. They do not show that the
factor charge plus the full margin was exceeded.

Peak charge also has a cost. In one completed 8-million-group attempt per
shape, the factor charge exceeded recorded peak process growth by 46.62% for
count, 36.80% for count plus sum, 49.98% for fixed strings, and 38.87% for varying
strings. The count case just above a vector-capacity boundary reached 99.46%.
These are individual results, not averages. A large peak charge does not prove
that an earlier allocation was covered.

The program has reached its human gate. The [design note](admission-design.md)
describes the proposal and its missing conditions. No production rule changed.
No new query ran. Implementation and further experiments require a new decision.

## First experimental version: ownership approval before code

The user has now authorized a separate opt-in experiment. The present behavior
must remain the default. Unsupported queries must be refused by the new mode.
Only one query may remain admitted at a time, including while its result lives.

A **query lease** is a proposed owner of the query's kept charge. It must stay
alive until execution state and every retained result have been destroyed.
Dropping the engine's reservation handle is not enough. Stage 1 showed why.

Arrow batches can share their buffers. A caller can clone a batch obtained
through a borrowed reference. That clone can outlive a wrapper placed around
the original result. The proposed result handle therefore hides raw Arrow
owners. Cloning the handle keeps the same query lease alive instead.

This changes the result ownership contract expected by the host. The user
required approval for that change. Work has stopped before implementation.
The design and alternatives are in [the retirement note](experimental-retirement-design.md).
A Savu-only implementation could test the design without changing the host,
but that would not establish compatibility with its present result interface.

The proposed fixed part is 2 MiB per query. It comes from recorded startup
growth plus its counter uncertainty, rounded up. It is a measured candidate,
not a guarantee. It stays separate from the background margin. The later test
must retain any reading above the frozen charge as a negative result.
No new query or measurement was run for this preparation.

## Approved opaque handles: implementation preparation

The user approved the Savu-only result interface. The host is unchanged.
The experiment is a separate, unpublished package. It is not a dependency of
the released library. Existing admission remains the default.

An **opaque handle** hides the engine's memory owners. It exposes a row count,
full value validation and output to a caller's sink. Clones share the query
lease. The sink's own allocations are the caller's and are not covered.
Eight compile-fail tests check that raw batches and schemas cannot escape.
An intentionally added batch getter made one of those tests fail.

The lease stays alive through completion, error and cancellation. Unregistering
an engine consumer only records an event. It does not retire the query.
Retirement requires zero reservations and no live tracked input or result
arrays. It reads the allocator before removing the charge.

The fixed part is now explicitly 2 MiB, separate from the margin. The new
baseline is taken before input allocation. Input grants belong to the query.
The largest planned string case fits the admission formula with only 1497545
bytes left. This is a capacity prediction, not a measured success.

## Retained-query experiment: completed

The [frozen schedule](experimental-admission-prediction.md) ran once.
All three old-guard controls passed. All 15 new-mode attempts matched their
predictions. There were no retries or changes to the settings.
The [report](experimental-admission-result.md) lists every attempt separately.

Three varying-string queries with 16 million groups completed. Their peak
reservation was 2126902020 bytes. Their kept charge was 4226360887 bytes.
The charge stayed below the limit after adding the separate margin.
No pool-effect reading exceeded its charge.

Three oversized single batches were refused before input construction and
before the engine ran. A **byte bound** limits the backing memory of a batch.
It cannot be evaded by taking a short slice of a large buffer.

At 1048576 groups, the result kept 16777216 buffer bytes. Adding one group
doubled that capacity to 33554432 bytes. Each case matched three times.
The query charge stayed the same in both cases. Copying the input earlier
had already set a larger peak grant.

Three queries were cancelled at a chosen reservation event. Cancellation did
not depend on elapsed time. The charge remained while a cancelled handle clone
was alive. It disappeared only after the last clone was destroyed.

**Retirement** removes the query's charge after its owners are destroyed.
Every experimental attempt recorded zero reservations and zero live tracked
input or result arrays at that moment. Every allocator interval fitted the
frozen range of plus or minus 2 MiB from the pre-input baseline.
Unregistration alone never retired a query.

These readings include process bookkeeping. They cannot identify every hidden
allocation. They also cannot rule out a small leak below the counter's resolution.
The 2 MiB fixed part is still a measured candidate, not a contractual guarantee.
Pool-effect readings do not observe every instant between calls.

The large string charge was 48.38% above the sampled allocator maximum in each
attempt. The boundary cases were about 126% above it. Those comparisons include
input grants. They are not the older post-input comparisons. No factor was
reduced to make these figures smaller.

The experiment is a separate, unpublished package. Present behavior stays
unchanged. The host is unchanged. Memory allocated by a caller's output sink
is outside the lease. No protection claim follows from these passing tests.
The authorized work stops after this report.

## Separate input accounting: initial stop, then authorized continuation

Draft PR #11 starts a new stage. The first variant has not changed.
An **input consumer** would own the input bytes in the ledger, separately from
the aggregate. The aggregate is the operation that groups rows and computes counts.
Its memory factor has no derivation for the input. The new proposal removes
that factor from input bytes. It is not presented as an optimization.

The source revealed a difficulty. The constructor builds one original input,
then makes all the independent batches. Both copies are alive together.
For the large varying-string case, their data buffers total 896007748 bytes.
This number is derived. It does not include all metadata.

A **retained peak** is the largest grant kept until the consumer holds nothing.
Freeing the original does not empty the input consumer. Its copied batches remain.
So the input charge cannot fall under the existing model.
The aggregate then needs a separate charge of 3334485068 bytes.
With the existing margin, the total is at least 4297601680 bytes.
That is 2634384 bytes above 4 GiB, before extra metadata.

This lower bound is larger than the first variant's charge plus margin.
Lowering a shared ledger limit cannot make the old variant refuse while this
new variant completes with the same construction and retained-peak rule.
The [derivation](input-consumer-derivation.md) records the arithmetic and source.
No constructor, model rule or ownership boundary was changed to avoid the result.

A **cooperative consumer** obtains coverage before holding bytes without it.
The current bulk input factories run after grants. Schema and registration
metadata can exist earlier. The full input therefore has no established
zero-step guarantee. Its complete allowance remains unknown.

The initial stage stopped before implementation and before freezing a schedule.
The user then kept the rule and allowed prediction b to include refusals.
The negative arithmetic remains on record. It was not tuned away.

The new experiment has two ledger entries. One covers input. The other covers
the aggregate and its result. A ledger entry is a recorded charge against the
limit. A peak is the largest grant, kept until retirement. The input factor is
one. Its fixed allowance is 196608 bytes, a measured candidate. The query keeps
its original factor and its separate 2 MiB allowance. Neither is the margin.

Opaque handles hide the memory owners from callers. Cloning a handle keeps its
lease alive. A lease keeps the charges recorded. Input retires first, then query,
only after the shared execution and all handles are gone. Pool unregistration
alone does not retire them. Weak tracking references are also cleared before
the readings, because they can keep small ownership headers allocated.

Tiny correctness, ownership and deliberate-fault checks ran without memory
sampling. The later large attempts follow a committed, pushed schedule.
The input is not claimed to have a zero step. A step is the extra memory
allowed beyond its grant. A reading above its own charge before query
registration would refute this candidate.

The new results are in [the input-consumer report](input-consumer-result.md).
The varying-string query completes under the combined rule at a 4 GiB limit.
It refuses under the split rule, as predicted. The input still keeps the peak
from building the original and all its copies. Splitting the entries does not
erase that peak. At a lower 3 GiB ledger limit, both rules refuse.
These refusals are partial traces. They do not show a completed query.

The numeric capacity test now affects the query charge. Adding one group,
from 1048576 to 1048577, raises that charge by 37469116 bytes under the split
rule. The combined rule charges the same amount for both sizes. The earlier
cost figures remain on record. This corrects what the factor applies to.
It is not a claim that splitting always saves room.

There is an important measurement limit. The allocator counter can lag behind
allocations on each thread. Its error bound is the allowed lag. Subtracting
two readings adds their bounds. The new baseline is read after the sampling
thread starts. The summed bound is 262144 bytes. The input's extra fixed
allowance is only 196608 bytes. Nominal readings fit, but this uncertainty
prevents a claim that startup memory definitely fits. The input needs a
positive step. A contractual size for that step is still unknown.

The schedule finished with three passing controls. The experiments produced
15 completed queries, nine expected refusals and six cancellations. No nominal
reading exceeded the live charge. There were 45 retirement readings. Every
counter interval fit the frozen 2 MiB window around the baseline. Split input
retired before query. Cancellation kept both charges through unregistration
and through the last cancelled handle. This supports the tested lifetime rule.
It does not prove that no small allocation survives retirement.

The sampler still matters. In the completed varying-string runs, pool callbacks
saw about 2.295 GB of process growth. Ordinary samples saw about 2.848 GB.
Neither is a continuous measurement. Each run has its own table in the report.
Refused and cancelled traces are labelled partial. The input uncertainty was
not fixed by changing its allowance or repeating a run.

## Public workload plans: what the four sheets cover

A physical plan lists the operators the engine would use to answer a query.
EXPLAIN asks for that plan without running the query. The new study recorded
65 public queries twice. It used one target partition, then the default of 12.
A partition is one stream of rows that can be processed separately.

The tables had the correct schemas but no data files. A schema lists column
types and whether a value may be missing. Statistics describe the data, such
as its row count. Those statistics were unknown, not zero. Real data could
change the selected plans. No memory was measured.

The sorting rules were saved before planning. The plan files stayed unchanged
during classification. A datasheet describes one operator shape under stated
conditions. A whole query is covered only when every operator that keeps state
has a matching sheet. None of these 130 plans meets that test.

There are 44 plans in group C. They need a new kind of sheet, such as sorting
or a buffered filter. There are 86 in group D. They also lack a needed bound,
such as the number of bytes in retained strings. Group D does not mean that
prediction is impossible. It names information missing before execution.
No plan is A, the covered group, or B, the group missing only hash-aggregate
shapes. All plans have some other blocker or a group-D condition.

A hash aggregate keeps a table of groups. A non-grouped aggregate computes one
summary over all rows and uses different code. The existing sheets cover the
first kind, not the second. A filter also keeps small batches while combining
them. It is not always a pass-through operation. Repartitioning sends rows to
different processing streams and can keep rows in queues. The default setting
adds such operators to many plans. Spilling writes retained data to temporary
files. Source inspection shows which operators can do that. No spill was run.

Not every string is unbounded. One query filters nation names to FRANCE or
GERMANY. Another filters ship modes to MAIL or SHIP. Those retained values have
known length limits. Other string columns have no such limit in the recorded
schema or query. The analysis keeps that distinction.

Six individual new sheets would each cover one ClickBench query at one
partition. Five describe non-grouped aggregates. One describes a buffered
filter over an Int64 column. Other candidates would leave additional blockers.
For example, a COUNT sheet alone covers q0. Queries q1 and q20 also need a
buffered-filter sheet. Counting all three as a gain from COUNT alone would be
wrong. This is a count of coverage gaps, not a recommendation to build sheets.

The gate permission was clarified on 2026-11-22. Existing small test queries
may run unchanged. The 65 workload queries remain forbidden to execute.
No memory figure from a gate test is part of this study. The
[coverage report](coverage-map.md) contains per-query decisions, source-backed
spill capabilities, counts and all remaining requirements for each candidate.

## Boundary round 1: changing one part at a time

A hash aggregate keeps a table of groups and a summary for each group.
A bucket is a slot in that table. Capacity counts the slots an allocation can
hold, not only the rows currently in use. This distinction matters when the
table or a vector grows.

The round used synthetic data. It did not run the public workload queries.
Two familiar group counts were chosen: one million and two million. Predictions,
the checker and the run order were saved and pushed before memory was sampled.
Two control runs checked the original Int64-key COUNT shape first.
Then each changed shape ran three times at each size. All 38 attempts passed
their frozen checks. No attempt was repeated or replaced.

Enabling temporary files added a reservation allowance. A reservation is the
number of bytes reported to the memory pool. The pool is the engine's shared
account. No actual spill happened in these runs. A spill writes state to disk.
The result therefore covers the presence of spill support, not its use.

A null key is a missing key value. It did not change the tested table-growth
arithmetic. It added a validity bitmap to the result. That bitmap marks which
keys are missing. Changing the key from Int64 to Int32 reduced key-buffer bytes.
It did not reduce the size of a hash-table entry.

Two keys selected different storage code. That code keeps extra row hashes
and work buffers. Its reported table size also uses a different counter.
The source formula accounted for those differences. All six attempts matched.
Hash collisions remain a limit. A collision means different keys have the same
hash value. The code can allocate lists for them. These runs did not prove
that such lists can always be ignored.

AVG, the average, keeps a count and a sum for each group. Its size report also
includes two vector headers. Its result keeps one of its state allocations.
Those details were predicted from source and matched in six attempts.
The final mixed-key case combined COUNT, SUM and AVG. Its numbers were derived
before any of the changed shapes ran. All six combined attempts matched too.

The evidence supports adding the named buffer terms within the selected storage
path. It does not support one formula for every fixed-width aggregate. The
whole process still has other allocations. Its measured growth above the named
containers was about 313000 to 442000 bytes at the selected samples. Every
counter interval fit the old measured tolerance. That tolerance is still not
a source guarantee.

Handoff is the moment a result leaves the aggregate but its memory stays alive.
Every result-held reading had zero aggregate reservation and live result
buffers. Their capacities matched the predictions. The sampler also saw more
growth than the pool callbacks did. A callback runs when the pool changes;
it cannot see every allocation between those changes. Neither method proves
that no shorter peak was missed.

The [boundary map](boundary-map.md) states the limits. The
[result report](boundary-round-1-result.md) gives every run separately.
No existing datasheet or admission mode was extended by this round.

## Round 2: a small result can still need a large working area

The source audit followed three operators. It did not run a query.

A filter does not reserve memory from the pool. It builds a mask to
decide which rows survive, then combines small outputs into batches for
the next operator. Even a filter that sends no columns can forward a
row count and build a mask. A slice of a batch can also keep the
original allocation alive.

A count without groups needs just one integer to remember its answer.
The recorded COUNT plan still turns the literal one into an array for
every incoming batch. That array is temporary. The aggregate registers
with the pool, but it only asks for increases in the size of its
accumulator after processing a batch. For this COUNT the increase is zero.

A top-k sort remembers at most k winning rows. A winning row can keep a
whole input batch alive. When the operator copies winners into a smaller
batch, the old batches and the new one can coexist. The reservation is
updated afterward, and the output can outlive it. A row limit by itself
is not a byte limit.

In the saved ClickBench q0 plan with one partition, COUNT is the only
retained operator missing a sheet. The saved scan cannot run. It says
nothing about what an executable scan reads, decodes or holds, and
the default plan adds stages that pass batches between partitions.
The [source audit](operator-audit-round-2.md) and
[candidate note](first-query-candidates.md) keep those missing bounds
separate. No whole-query test was selected.

## Boundary round 2: a flat pool can hide batch work

The synthetic filter and COUNT fixtures were run with an explicit cap
on rows and backing bytes per input batch. Both controls matched.
In all 30 fixture attempts, the query added zero bytes to the pool.
The allocator still moved: COUNT builds a temporary literal array,
and the filters build a row mask. Those are different from the
bytes still held by the input and by the returned result.

The owned-batch filter returned 16 distinct original buffers. The
slice filter returned 16 slices of a single buffer. Each slice kept
that entire allocation alive, even after the input plan was dropped.
The batch count and ownership rules therefore matter alongside the
per-batch cap. A pool reading alone cannot tell which rule applies.

The exact pool and buffer checks matched. The allocator comparison
remained undecided in every attempt: the counter's uncertainty
crossed the lower edge of the old residual tolerance. The source
formulas remain consistent with the evidence, but no whole-process
or file-backed bound follows. The [result report](boundary-round-2-result.md)
lists the runs separately.

## First whole-query run on a file

q0 stays in the **no bound** tier. The study checked derived quantities
on one file at one partition and one q0 limit, and observed some of the
other memory. It produces no benchmark result or timing.

### Observed

On `fedora.fritz.box` (x86_64), the two controls passed in individual
4 GiB cgroups. All three q0 attempts completed in individual 512 MiB
cgroups. Both limits used zero swap. Each q0 attempt counted 99,997,497
rows, returned one 8-byte value, and recorded zero bytes added to the
engine pool. [Individual results](q0-result.md)

### Proved or derived

This Parquet file stores groups of rows. Its footer records the row
count for each group. With statistics disabled for planning, the engine
still runs the COUNT and sends it batches containing row counts without
column values. The recorded reads were the two footer ranges. The pool
only sees bytes that the engine declares. The COUNT's zero-byte requests
therefore leave the file reader, footer parser and other allocations outside
that pool account. [Final ledger](q0-ledger.md)

### Unknown

The requested-live allocator samples rose by about 13 million bytes in
each attempt. The readings include several kinds of work and leave short
peaks unseen. The first run's cgroup already had about 108 million bytes
of file-backed charge before table registration. That reading covers the
whole cgroup. The separate check of the hits file found zero resident
pages before every attempt. These readings leave the source of the first
run's file-backed charge open.

### Blocked

A whole-query admission claim needs bounds for the footer parser and caches,
the memory held between steps, and the rest of the process. It also needs
evidence of when the final holder of shared data and any outstanding I/O
release their charge. The three completions leave those requirements open.
