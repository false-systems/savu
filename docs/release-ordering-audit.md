# Reservation release audit — DataFusion 55.2.0

Source-only audit, 2026-11-21. No workloads, benchmarks, implementation changes,
or new upstream issues. **S** means read from source. **I** means inferred from
that source and Rust's destruction rules. A necessary step is not a proved
sufficient step for the whole consumer.

## Version and an attribution correction

**S:** Savu's `Cargo.lock` resolves `datafusion-execution` and
`datafusion-physical-plan` to 55.2.0. Their cached crate archive SHA-256 values
match the lockfile, respectively
`39cfdd5ac0769d1e74a885450e49fde8f63ca7ab41eb479a068564aaea80b837` and
`b1451d6817e5ac0dd21819b19949d1c420ab51d748f55dd9a96ecb5418a24c97`.
Freshly extracted `src` trees compare identically to the inspected cache.
All DataFusion source links below name that release, not main.

**S:** The committed [rerun stderr](evidence/group-count-rerun/stderr.log),
lines 8 and 11–16, names `AggregateExec: mode=Single` and
`SingleHashAggregateStream[0]`. `AggregateExec::execute_typed`
([aggregates/mod.rs:1183–1229][dispatch]) dispatches to the migrated streams
when enabled, retaining `GroupedHashAggregateStream` as a fallback.
`should_use_single_hash_stream` ([mod.rs:1274–1281][single-select]) selects the
unordered, single-grouping-set, non-limit Single/SinglePartitioned path.

**I:** Earlier reports' attribution of this measured execution to the legacy
`GroupedHashAggregateStream` was too specific and is corrected here. The
allocate-before-reserve mechanism survives this correction, but its emit,
spill and error lifetimes differ. This report covers the measured Single
implementation, the other migrated grouped streams, legacy fallback, and
sort/hash-join dependencies. Scalar aggregation and priority-queue aggregation
are different implementations, not evidence about this GROUP BY path.

## Reading the verdicts

Let `C+` be the consumer's total commitment immediately after a release,
including sibling reservations made with `new_empty`. Let `R` be the unique
backing allocations still attributed to its remaining state, `Q` additional
retained output/temporary backing bytes, and `U = max(C+ - R, 0)` actual slack.
Do not count a shared buffer twice. The exact necessary and sufficient
release condition is `step >= max(R + Q - C+, 0)`.

**I:** When `R <= C+` is independently established, this becomes
`step >= max(Q - U, 0)`. An estimated state size is not that independent
establishment. A table entry saying “unknown” is not a zero-slack assumption.
“Step 0 for the released buffers” below deliberately does not certify all
metadata or every alias of the entire consumer.

Allocator retention of pages after deallocation is outside this audit.
“Freed” here means the last relevant owner relinquishes the allocation, not
that `memory.current` falls. The abstract contract's physical-charge margin
still needs a separate justification.

## Reservation API

**S:** In [`MemoryReservation`, memory_pool/mod.rs:393–521][reservation]:

- `free` (393–398) swaps its size to zero, then calls `pool.shrink(old)`.
  It does not own or free application buffers.
- `shrink` (406–416) subtracts with a checked atomic update, panicking on
  underflow, then calls `pool.shrink(amount)`. `try_shrink` (423–438) instead
  returns an error on underflow, with no change, and returns the remaining
  size on success.
- `resize` (442–448) and `try_resize` (452–461) delegate a decrease to those
  shrink operations. A failed fallible increase leaves the reservation
  unchanged. These operations do not inspect held memory.
- `split` (489–500) moves part of the local size to a new reservation sharing
  the registration. `take` (513–515) splits all of it. **Neither lowers the
  pool count or total commitment of that consumer.** `new_empty` (504–509)
  likewise adds no pool charge.
- `Drop::drop` (518–521) calls `free`. Afterwards its registration field is
  dropped. The last `SharedRegistration` calls `pool.unregister`
  ([mod.rs:358–366][registration]).
- `GreedyMemoryPool::shrink` subtracts from the pool counter synchronously
  ([pool.rs:102–104][greedy]). The pool trait is extensible; it is not an
  allocator interceptor. Local reservation update and pool callback are
  separate operations, not an atomic transaction involving buffers.

## Release sites

Each source reference identifies the function and line containing the
operation. Repeated calls to a shared helper are listed by lifecycle site.
Bounds are on retained allocations, not elapsed time. “No bound found” means
no justified numeric maximum in the inspected contract, not infinite memory
in a particular execution.

| Site (S: source and function) | Operator | Ordering (S) | Retained memory and holder; lifetime (I unless stated) | Bound (I) | Known slack | Verdict (I) |
|---|---|---|---|---|---|---|
| S1 [`handle_reading_input`, single_stream.rs:441–455][single-read] | Single hash aggregate | Aggregate batch first, then resize, which may decrease for a state-changing accumulator | Table remains; current input `batch` remains local through the match arm. Evaluated argument temporaries have returned from `aggregate_batch_inner` | Remaining table and input aliases; arbitrary accumulator has no bound found | Spill estimate adds `4 × building groups` at [393–407][single-size]; not verified free slack | Unknown: `step >= [held-C+]₊` |
| S2 [`handle_spilling`, :546–563][single-spill] | Single | `spill_table` completes before resizing to table size, including on spill error | Iterator-owned state batch is gone when synchronous spill call returns; empty table, context and file metadata remain | No retained spill-batch payload from the consumed iterator; residual metadata unbounded here | Table-size estimate only | Step 0 for relinquished spill buffers; whole consumer unknown |
| S3 [`handle_preparing_merge_input`, :592–606][single-merge] | Single | Spill, explicitly drop table, resize to zero, then construct replay | Spill context and file list survive; replay gets sibling empty reservations, later charged separately | File-list/context bytes: no bound found | Old reservation zero; siblings initially zero | Step 0 for destroyed table; metadata/merge obligations remain |
| S4 [`handle_producing_output`, :667–689][single-output] | Single, non-last output | Materialize/slice, then resize to `hash_table.memory_size()` | Full materialized output backing remains in table and outgoing slice. It is counted once, not one allocation per slice | `Q` is shared with retained output; reported size covers full materialized batch, [common.rs:262–287,484–501][table-output] | No proven whole-consumer slack | Unknown for full envelope; unlike legacy, full materialized output remains in the reported state |
| S5 Same function, :672–687 | Single, last output | Drop table, resize to **zero**, then return batch | Local batch retains full result backing until downstream drops its last alias; previous slices may also retain it | For non-null Int64 key + COUNT: values alone `Q = 8(cap_keys + cap_counts) >= 16G`; see [primitive::emit][primitive-emit] and [Count::evaluate][count-emit] | Zero for this reservation; no sibling in the non-spill path | **Positive step at least Q while output remains attributed to this consumer**; no whole-consumer sufficiency claimed |
| S6 [`handle_producing_output`, :692–699; `poll_next`, :798–801][single-output] | Single, empty/end | Drop table before zeroing; Done repeats zeroing | No table/output from the empty branch; schema/metrics still owned | Payload zero for this branch; metadata unknown | Zero | Step 0 for destroyed table; whole consumer unknown |
| S7 [`poll_next`, :810–818; :792–796][single-error] | Single, terminal error | Handler's owned state is discarded, input closed, then `free`; subsequent Error poll repeats free | Table buffers already dropped; external aliases and stream metadata can survive | No table payload; aliases/metadata unknown | Zero for stream reservation | Step 0 for destroyed table; not a proof about shared input/background |
| S8 [`SingleHashAggregateStream` fields :87–102][single-fields], implicit drop | Single, cancellation | Reservation field drops **before state** | Entire state-owned table/output/spill context still lives until the later `state` field is dropped; a replay stream can have sibling reservations | `step >= [H_state - C_siblings]₊`; in non-spill building state `C_siblings=0` | Own reservation zero | **Positive step at least all still-owned state**, not merely the most recent growth |
| P1 [`handle_reading_input`, hash_stream.rs:644–658][partial-pressure] | Partial hash | Resize after batch; on pressure take state batch, then resize again | `state_batch_result` owns emitted state while table's payload has moved out; next state retains it across polls | Whole state-batch backing `Q`, plus residual table | No proven slack | Unknown generally; needs `step >= [R+Q-C+]₊` |
| P2 [`handle_emitting_on_memory_pressure`, :728–752][partial-emission] | Partial hash, early emit | No further release; prior P1 release remains in force | `remaining_groups` and slices share the whole emitted backing until last slice dies | Whole backing, not configured output rows | No new commitment | Same P1 requirement throughout early emission |
| P3 [`handle_producing_output`, :778–815][partial-output] | Partial hash, terminal/skip transition | Resize after output; zero on exhausted table/None | Returned batch survives; optional skip table can survive with zero reported old-table commitment | `Q` plus skip-table state; no bound found | None proven | Positive step for retained uncharged output; otherwise unknown |
| P4 [`poll_next`, :967–991][partial-error] | Partial hash, error/end | Terminal error discards handler state, closes input, frees; Done zeroes | No discarded table payload; stream metadata remains | Metadata unknown | Zero | Step 0 for destroyed table; full consumer unknown |
| F1 [`handle_reading_input`, :1178–1185; `handle_spilling`, :1280–1286][final-spill] | Final hash | Resize after merging batch; resize after synchronous spill returns | Same distinction as S1/S2; input contains intermediate states | Accumulator state can exceed raw-row width; no universal bound | Extra `4G` estimate, [reservation_size_for_table :1101][final-size] | Unknown; step 0 only for already-destroyed spill buffers |
| F2 [`handle_preparing_merge_input`, :1326–1336][final-merge] | Final hash | Drop table, zero, create sibling replay | Context/file metadata; same S3 | No bound found | Zero before replay | Same S3 |
| F3 [`handle_producing_output`, :1400–1431][final-output] | Final hash, output/end | Non-last resize; last drop table then zero while batch local; empty drop then zero | Materialized backing on output; none on empty branch | Same S4–S6, with aggregate-specific output width | Zero on last output | Needs at least retained output at last release; whole bound unknown |
| F4 [`poll_next`, :1526–1552][final-error] | Final hash, error/end | Discard state and input, then free | Same S7 | Same S7 | Zero | Same S7 |
| O1 [`handle_reading_input`, ordered_final_stream.rs:450–455,497–511][ordered-read] | Ordered final, including spill replay | Resize after aggregation, again after early output | Output batch local; incomplete groups remain in table | `R+Q`; variable keys/state unconstrained | Sorting allowance is an estimate, not proven unused | Unknown, requires `[R+Q-C+]₊` |
| O2 [`handle_spilling`, :606–614; `handle_preparing_merge_input`, :655–665][ordered-spill] | Ordered final | Synchronous spill then resize; explicit drop before zero on replay | Context/file metadata after payload destroyed | As S2/S3 | None proven | Step 0 for destroyed buffers only |
| O3 [`handle_producing_output`, :741–779][ordered-output] | Ordered final | Last: drop table, zero, return batch; non-last: resize; None: drop then zero | Output survives release | `Q` plus residual state | Zero at last release | At least Q on last output; other cases unknown |
| O4 [`poll_next`, :868–886][ordered-error] | Ordered final, error/end | Explicit `drop(next_state)`, close input, free on error; Done zeroes | Metadata/external aliases | No payload from destroyed state | Zero | Step 0 for destroyed state only |
| R1 [`handle_reading_input`, partial_reduce_stream.rs:218–235][reduce-read] | Partial reduce | Resize after update; error returns original state, not a free | Failed growth leaves table and old commitment alive across error return | Growth above old commitment unbounded here | Old commitment retained | Unknown; this is not Single's prompt cleanup |
| R2 [`handle_producing_output`, :279–303; `poll_next`, :360–374][reduce-output] | Partial reduce | Resize after output; zero on None/Done | Batch survives; errors preserve original state | Same shared materialization bound | Zero on exhaustion | Positive output requirement; full envelope unknown |
| OP1 [`handle_reading_input`, ordered_partial_stream.rs:252–271; `resize_or_take_state_batch`, :296–310][ordered-partial-read] | Ordered partial | Resize after update/early output; pressure materializes state before lowering | Local batch, then async emitter owns it; table can remain | `Q` plus residual table | None proven | Unknown, requires `[R+Q-C+]₊` |
| OP2 [`handle_draining_final`, :328–345][ordered-partial-end] | Ordered partial | Last: drop table then zero before awaiting emission; other outputs resize | Emitter-held batch survives across await | Whole output backing Q | Zero on last | At least Q on last; other outputs unknown |
| L1 [`update_memory_reservation`, grouped_hash_stream.rs:983–1014][legacy-size] | Legacy grouped hash, normal batch | Batch processing precedes resize; callers include :710 and retry :948–979 | Persistent state; input and any temporary caller-owned output | `R` plus caller-owned Q | Spill mode reports extra accumulator+key estimate, not established actual slack | Unknown |
| L2 [`emit`, :1019–1053][legacy-emit] | Legacy, ordered early/pressure/EOF/skip output | Keys and accumulator values move to local columns, then resize **before RecordBatch construction** | Columns remain local, then `ProducingOutput`, then caller; slices share backing | Q is all retained emitted backing, not just slice rows | Extra sort allowance only if spilling and groups remain; zero such allowance after all groups leave | Needs `[R+Q-C+]₊`; no universal numeric X |
| L3 [`spill`, :1167–1177][legacy-spill] | Legacy, spill start | `emit(All,true)` already lowers; clear/shrink and resize again while emitted batch local | Whole emitted state batch alive before sort | Q; COUNT values at least 16G for the measured schema if this path were selected | No remaining-group sort headroom after emit-all | Positive retained-output requirement unless other real slack covers it |
| L4 [`spill`, :1186–1211][legacy-spill] | Legacy, spill finish | Grow for estimated sort scratch, synchronously consume iterator, then shrink scratch | Iterator's batch gone before scratch shrink; table/metadata remain | Scratch estimate is not a proved sort bound | The just-released scratch is unused after iterator destruction | Step 0 for destroyed sort scratch; residual envelope unknown |
| L5 [`set_input_done_and_produce_output`, :1255–1321; `poll_next`, :811–824][legacy-end] | Legacy, EOF/spill replay/Done | EOF emit delegates L2; spilled path clears and replaces ordering then resizes; Done clears then resizes | Replay input uses sibling reservation; output uses L2 ownership | Metadata, aliases, replay buffers as applicable | Sibling reservation is still commitment, not free room | Unknown overall; no additional release hidden in output slicing |
| L6 [`poll_next`, :721–724 and :657–710][legacy-poll]; fields :274–375 | Legacy, errors/cancellation | Errors return without explicit free; implicit drop later, main state fields before reservation | On error state remains until caller drops stream. At drop: later fields/aliases can survive | No bound found on aliases/metadata | Commitment retained until destructor | Step 0 for uniquely owned earlier-field buffers at drop; full consumer unknown |
| D1 [hash_stream fields :141–171,236–254][hash-fields]; [partial_reduce :71–86][reduce-read]; [ordered_final :64–69][ordered-fields] | Migrated grouped streams, cancellation | Reservation declared before state | State persists until its later field destructor | At least `[H_state-C_siblings]₊` | Own commitment zero | Same positive teardown requirement as S8 |
| D2 [ordered_partial :113–119; `create_stream` :211–227][ordered-partial-fields] | Ordered partial, drop/error | Unstarted struct has reservation before table; started async code moves table into a local | Started future cancellation depends on suspended locals/ownership; cannot infer it from struct order alone | No complete generated-future bound found | Unknown | Positive requirement for unstarted table if populated; started cancellation unknown |
| T1 [`ExternalSorter::consume_and_spill_append`, sort.rs:427–435][sort-append] | Sort | Take batch vector, **free reservation before writing batches** | Local vector/iterator owns input buffers until each is written/dropped; error drops remainder | Q = unique backing of remaining vector | Zero for this reservation; merge sibling headroom may still exist, not proved unused | Needs `[Q+R-C_siblings]₊` |
| T2 [`ExternalSorter::sort`, :378; `spill`, :479; `reserve_memory_for_merge`, :783–790][sort-headroom] | Sort | Release pre-reserved merge headroom before sort; configured-headroom resize can lower | No dedicated buffers assigned to headroom itself; existing input still reserved separately | Actual remaining-state deficit unknown | Released headroom unused by its intended phase | Step 0 for unused headroom; not global step-0 proof |
| T3 [`in_mem_sort`, :624–628; `coalesce_in_mem_batches_into_runs`, :717–719][sort-resize] | Sort | Concatenate, clear old vector, resize; coalescing resizes after constructing new runs | New batches remain; old aliases possible | Reported batch sizes, not a proof of unique heap ownership | No proven actual slack | Unknown; `[held-C+]₊` |
| T4 [`sort_batch_stream`, :747–772][sort-batch] | Sort | Build sorted outputs, resize, wrap outputs and reservation | Original input batch still local while sorted outputs exist; outputs retained by wrapper | Q for original input + output backing union | No proved spare commitment beyond reported outputs | Unknown, needs uncovered original/temporary bytes |
| T5 [`ReservationStream::poll_next`, stream.rs:780–796][reservation-stream] | Sort output | Shrink batch-size charge **before returning that batch**; on None free before replacing inner | Yielded batch alive outside wrapper; exhausted inner can retain buffers until replaced | Returned Q plus retained inner; aliases may keep larger backing | Per-batch report removed; none proven for returned Q | Positive uncovered-output requirement; EOF residual unknown |
| T6 [`BatchBuilder::finish`, sorts/builder.rs:152–197][merge-builder] | Sort-preserving merge | Output columns constructed; consumed input refs dropped, then shrink | Output columns local; retained cursors may alias old input | Q output plus shared retained input | Reported floor `max(batches_mem_used,initial_reservation)`; **actual free slack not proved** | Unknown, needs `[R+Q-C+]₊` |
| T7 [`RowCursorStream::convert_batch`, sorts/stream.rs:179–200][row-cursor] | Merge cursor | Resize after converter append; per-Rows reservation created separately | Rows kept in `ReusableRows` via Arc as well as cursor | Q = reused rows' backing | Converter-size report; no proven Rows slack after cursor reservation drops | Unknown; shared Rows need coverage until last owner drops |
| T8 [`get_sorted_spill_files_to_merge`, multi_level_merge.rs:504–521][merge-seating] | Merge | On seating failure free provisional reservation before retry | No streams opened for that provisional attempt | No data buffers allocated against that provisional charge yet | Entire provisional charge unused by this attempt | Step 0 for provisional charge |
| T9 [`split_spill_file_in_half`, :619–625][merge-split] | Merge/re-spill | Await spill of borrowed stream, free before local stream destruction | Exhausted `halved` stream can retain internals until scope exit | No bound found on retained internals | Zero for its reservation | Unknown |
| T10 [`StreamAttachedReservation::poll_next`, :738–752][attached] | Merge | On error/None free while inner stream stays in wrapper | Inner stream until wrapper drop; shared aliases can live longer | No bound found | Zero for attached reservation | Unknown; requires retained inner bytes not covered by siblings |
| T11 [`TopK::insert_batch`, topk/mod.rs:452–470; `emit`, :789–829][topk] | Limited sort | Resize after compaction; emit moves heap into output, residual self/reservation drops at return | Returned batches outlive TopK; cancellation drops reservation before heap | Q output, or entire later-field state on cancellation | No proven slack; own commitment zero at teardown | Positive uncovered-output/state requirement |
| T12 [`PartitionedTopK::insert_batch` :1402 / `emit` :1409–1469][partition-topk] | Partitioned limited sort | Post-update resize; emit consumes self, no reservation token on result | Per-partition output/heap aliases survive | No bound from k alone on partition count/row width | None proven | Unknown, positive retained payload at zero commitment |
| T13 [`PartitionedTopKRank::insert_batch` :1743 / `emit` :1752–1818][rank-topk] | Rank limited sort | Same post-update resize and consuming emit | Tied rows and partition state/output survive | k does not bound number of ties | None proven | Unknown, positive retained payload at zero commitment |
| J1 [`collect_left_input`, hash_join/exec.rs:2248–2287][join-build] | Hash join, build errors/drop | BuildSideState's batches precede reservation; after destructuring, local bindings have different drop order | After destructuring, `reservation` binding is later than `batches`: on ordinary error return it drops first; batches persist until their binding drops | Unique retained batch backing Q | Own commitment zero; no proven spare charge | Positive Q requirement for that ordinary error path; suspended-future cancellation not generalized |
| J2 [`JoinLeftData` fields :194–223; construction :2388–2425][join-data] | Hash join, final build-state drop | Main map/batch/value fields precede reservation, but `bounds` and `membership` follow it | `membership=Map(Arc::clone(map))` can retain entire map after reservation release until later membership drop; external filter clones may last longer | Q includes map for Map strategy, or retained InList/bounds; no uniform byte bound found | Zero for its reservation | Positive Q requirement where that alias exists; not a blanket step-0 join verdict |
| J3 [`HashJoinStream::poll_next`, stream.rs:625–631][join-end] | Hash join, normal EOF/error | No explicit shrink/free/resize at output or EOF; build state is retained | Arc build state until final owner drops; output batches have no attached reservation | Release occurs at J1/J2 owners, not at each output | Build commitment still present until owner drop | No release here; output/background and eventual-drop obligations remain |

## Drop order and ownership

**S:** Rust drops struct fields in declaration order, and local bindings in
reverse declaration order ([Rust Reference, destructors][rust-drop]). The
inspected aggregate, sort and TopK structs have no custom `Drop` that reverses
their field order. Hash join's `BuildReportHandle` has a separate reporting
destructor ([hash_join/stream.rs:280][join-report]), not a replacement
destructor for `JoinLeftData`.

**S → I:** Relevant field sequences, ignoring scalars with no buffer ownership:

- Single: `schema, input, baseline_metrics, reservation, state`
  ([single_stream.rs:87–102][single-fields]): reservation before table.
  Partial/Final/PartialReduce/OrderedFinal likewise put reservation before
  lifecycle state (D1). This differs from legacy's `input, exec_state,
  group_values, current_group_indices, accumulators, group_ordering,
  spill_state, skip_probe, reservation, ...` ([grouped_hash_stream.rs:274–375][legacy-fields]).
- ExternalSorter: input batches/spill list/metrics/runtime before reservation,
  spill manager and merge reservation afterwards ([sort.rs:212–263][sort-fields]).
  `ReservationStream`: inner before reservation ([stream.rs:753–756][reservation-stream]).
  `StreamAttachedReservation`: stream before reservation ([multi_level_merge.rs:714–716][attached]).
- BatchBuilder: batches before reservation, but cursors/indices after it
  ([builder.rs:39–69][merge-builder]). RowCursorStream: converter/streams,
  reservation, reusable rows ([stream.rs:133–142][row-cursor]). RowValues and
  ArrayValues put their data reference before their reservation
  ([cursor.rs:169–174,431–440][cursor-values]); that does not destroy other
  Arc owners held by ReusableRows ([stream.rs:98–123][row-reuse]).
- TopK: reservation before converter/scratch/heap; both partitioned variants
  likewise before converters/heaps/states ([topk/mod.rs:113–135][topk-fields],
  [1261–1278][partition-topk], [1525–1546][rank-topk]).
- JoinLeftData: map, batch, values, bitmap, probe counter, reservation, bounds,
  membership, flags ([exec.rs:194–223][join-data]). The membership alias is why
  “buffers before reservation” is insufficient here. BuildSideState: batches,
  row count, metrics, reservation, bounds accumulators, memory counter
  ([exec.rs:2149–2158][join-build-state]).

**I:** Last-registration drop also unregisters the consumer. If a table still
lives in a later field, draft 5's separate retirement requirement (held and
commitment both zero before retirement) is not established by this lifecycle.
A large step can cover the earlier release inequality while the consumer is
live; it does not by itself justify unregistering a still-owning consumer.
Charging the remaining bytes as background would instead require margin
coverage, not make the bytes disappear.

**S → I, handoff:** Single/Final/Partial output is a plain `RecordBatch`, not a
reservation-carrying owner (S4–S5, P2–P3, F3). Legacy does the same (L2).
Replay inside Single creates two sibling reservations under the same
registration ([single_stream.rs:283–306][replay]); this is an explicit
reservation relationship, unlike downstream output. Sort's wrapper charges
stored batches, then removes the yielded batch charge (T5). Hash join keeps
its build reservation, but returns output with no output-specific reservation
(J3). A later operator may make a reservation of its own; none of these
handoffs atomically transfers one to it. Until that occurs, an externally
held unreserved batch is background under the stated contract.

**S:** In this harness the caller is `collect`, with resulting batches kept for
validation ([admission_boundary.rs:284–305](../crates/savu/examples/admission_boundary.rs#L284)).
It installs no reservation for those collected results. **I:** Consequently
their payload is background after handoff, rather than a permanently retained
aggregate step. Immediately before handoff S5 still requires that same payload
to be covered. A fixed margin also needs to accommodate the collected results.

## What is still unknown

- **I:** No release site requires infinite memory in a particular finite trace.
  No single finite, workload-independent step is established for arbitrary
  groups, widths, accumulators, retained aliases, or spill metadata. These are
  different statements; “no bound found” is not a proof of infinity.
- **I:** No actual-unused-slack certificate follows from the size estimates.
  At zero commitment the output/state requirements above are direct; elsewhere
  the exact threshold remains `[held-C+]₊` until held memory is bounded.
- **I:** The lifecycle problem at unregister, asynchronous cancellation
  details, external alias lifetime, margin coverage, and arbitrary accumulator
  implementations prevent whole-operator certification from this table.
- **S:** This audit did not execute cancellation, spill, output or error tests.
  Source ordering is evidence of ordering, not a timing measurement. The
  separately authorized repository gate reused cached results for all six
  tasks; no task executed anew. `sykli verify` accepted the receipt and
  `git diff --cached --check` passed. Cached software checks do not validate
  the audit's deductions or supply missing measurements.

The [aggregate-bound audit](aggregate-bound-audit.md) must include S5 and S8,
not just growth before S1's reservation request.

[reservation]: https://github.com/apache/datafusion/blob/55.2.0/datafusion/execution/src/memory_pool/mod.rs#L393-L521
[registration]: https://github.com/apache/datafusion/blob/55.2.0/datafusion/execution/src/memory_pool/mod.rs#L358-L366
[greedy]: https://github.com/apache/datafusion/blob/55.2.0/datafusion/execution/src/memory_pool/pool.rs#L102-L120
[dispatch]: https://github.com/apache/datafusion/blob/55.2.0/datafusion/physical-plan/src/aggregates/mod.rs#L1183-L1229
[single-select]: https://github.com/apache/datafusion/blob/55.2.0/datafusion/physical-plan/src/aggregates/mod.rs#L1274-L1281
[single-read]: https://github.com/apache/datafusion/blob/55.2.0/datafusion/physical-plan/src/aggregates/single_stream.rs#L438-L479
[single-size]: https://github.com/apache/datafusion/blob/55.2.0/datafusion/physical-plan/src/aggregates/single_stream.rs#L393-L407
[single-spill]: https://github.com/apache/datafusion/blob/55.2.0/datafusion/physical-plan/src/aggregates/single_stream.rs#L523-L564
[single-merge]: https://github.com/apache/datafusion/blob/55.2.0/datafusion/physical-plan/src/aggregates/single_stream.rs#L576-L614
[single-output]: https://github.com/apache/datafusion/blob/55.2.0/datafusion/physical-plan/src/aggregates/single_stream.rs#L654-L699
[single-error]: https://github.com/apache/datafusion/blob/55.2.0/datafusion/physical-plan/src/aggregates/single_stream.rs#L792-L818
[single-fields]: https://github.com/apache/datafusion/blob/55.2.0/datafusion/physical-plan/src/aggregates/single_stream.rs#L87-L159
[table-output]: https://github.com/apache/datafusion/blob/55.2.0/datafusion/physical-plan/src/aggregates/aggregate_hash_table/common.rs#L225-L287
[primitive-emit]: https://github.com/apache/datafusion/blob/55.2.0/datafusion/physical-plan/src/aggregates/group_values/single_group_by/primitive.rs#L192-L239
[count-emit]: https://github.com/apache/datafusion/blob/55.2.0/datafusion/functions-aggregate/src/count.rs#L700-L715
[partial-pressure]: https://github.com/apache/datafusion/blob/55.2.0/datafusion/physical-plan/src/aggregates/hash_stream.rs#L644-L679
[partial-emission]: https://github.com/apache/datafusion/blob/55.2.0/datafusion/physical-plan/src/aggregates/hash_stream.rs#L714-L753
[partial-output]: https://github.com/apache/datafusion/blob/55.2.0/datafusion/physical-plan/src/aggregates/hash_stream.rs#L761-L817
[partial-error]: https://github.com/apache/datafusion/blob/55.2.0/datafusion/physical-plan/src/aggregates/hash_stream.rs#L967-L992
[final-size]: https://github.com/apache/datafusion/blob/55.2.0/datafusion/physical-plan/src/aggregates/hash_stream.rs#L1101-L1115
[final-spill]: https://github.com/apache/datafusion/blob/55.2.0/datafusion/physical-plan/src/aggregates/hash_stream.rs#L1178-L1286
[final-merge]: https://github.com/apache/datafusion/blob/55.2.0/datafusion/physical-plan/src/aggregates/hash_stream.rs#L1323-L1339
[final-output]: https://github.com/apache/datafusion/blob/55.2.0/datafusion/physical-plan/src/aggregates/hash_stream.rs#L1390-L1431
[final-error]: https://github.com/apache/datafusion/blob/55.2.0/datafusion/physical-plan/src/aggregates/hash_stream.rs#L1526-L1552
[hash-fields]: https://github.com/apache/datafusion/blob/55.2.0/datafusion/physical-plan/src/aggregates/hash_stream.rs#L141-L254
[ordered-fields]: https://github.com/apache/datafusion/blob/55.2.0/datafusion/physical-plan/src/aggregates/ordered_final_stream.rs#L64-L69
[ordered-read]: https://github.com/apache/datafusion/blob/55.2.0/datafusion/physical-plan/src/aggregates/ordered_final_stream.rs#L450-L519
[ordered-spill]: https://github.com/apache/datafusion/blob/55.2.0/datafusion/physical-plan/src/aggregates/ordered_final_stream.rs#L606-L665
[ordered-output]: https://github.com/apache/datafusion/blob/55.2.0/datafusion/physical-plan/src/aggregates/ordered_final_stream.rs#L728-L779
[ordered-error]: https://github.com/apache/datafusion/blob/55.2.0/datafusion/physical-plan/src/aggregates/ordered_final_stream.rs#L868-L886
[reduce-read]: https://github.com/apache/datafusion/blob/55.2.0/datafusion/physical-plan/src/aggregates/partial_reduce_stream.rs#L71-L235
[reduce-output]: https://github.com/apache/datafusion/blob/55.2.0/datafusion/physical-plan/src/aggregates/partial_reduce_stream.rs#L267-L374
[ordered-partial-fields]: https://github.com/apache/datafusion/blob/55.2.0/datafusion/physical-plan/src/aggregates/ordered_partial_stream.rs#L113-L227
[ordered-partial-read]: https://github.com/apache/datafusion/blob/55.2.0/datafusion/physical-plan/src/aggregates/ordered_partial_stream.rs#L239-L310
[ordered-partial-end]: https://github.com/apache/datafusion/blob/55.2.0/datafusion/physical-plan/src/aggregates/ordered_partial_stream.rs#L320-L345
[legacy-fields]: https://github.com/apache/datafusion/blob/55.2.0/datafusion/physical-plan/src/aggregates/grouped_hash_stream.rs#L274-L375
[legacy-size]: https://github.com/apache/datafusion/blob/55.2.0/datafusion/physical-plan/src/aggregates/grouped_hash_stream.rs#L947-L1014
[legacy-emit]: https://github.com/apache/datafusion/blob/55.2.0/datafusion/physical-plan/src/aggregates/grouped_hash_stream.rs#L1019-L1053
[legacy-spill]: https://github.com/apache/datafusion/blob/55.2.0/datafusion/physical-plan/src/aggregates/grouped_hash_stream.rs#L1167-L1215
[legacy-end]: https://github.com/apache/datafusion/blob/55.2.0/datafusion/physical-plan/src/aggregates/grouped_hash_stream.rs#L1255-L1321
[legacy-poll]: https://github.com/apache/datafusion/blob/55.2.0/datafusion/physical-plan/src/aggregates/grouped_hash_stream.rs#L635-L824
[sort-append]: https://github.com/apache/datafusion/blob/55.2.0/datafusion/physical-plan/src/sorts/sort.rs#L411-L435
[sort-headroom]: https://github.com/apache/datafusion/blob/55.2.0/datafusion/physical-plan/src/sorts/sort.rs#L378
[sort-resize]: https://github.com/apache/datafusion/blob/55.2.0/datafusion/physical-plan/src/sorts/sort.rs#L592-L719
[sort-batch]: https://github.com/apache/datafusion/blob/55.2.0/datafusion/physical-plan/src/sorts/sort.rs#L733-L775
[sort-fields]: https://github.com/apache/datafusion/blob/55.2.0/datafusion/physical-plan/src/sorts/sort.rs#L212-L263
[reservation-stream]: https://github.com/apache/datafusion/blob/55.2.0/datafusion/physical-plan/src/stream.rs#L753-L799
[merge-builder]: https://github.com/apache/datafusion/blob/55.2.0/datafusion/physical-plan/src/sorts/builder.rs#L39-L197
[row-cursor]: https://github.com/apache/datafusion/blob/55.2.0/datafusion/physical-plan/src/sorts/stream.rs#L133-L200
[row-reuse]: https://github.com/apache/datafusion/blob/55.2.0/datafusion/physical-plan/src/sorts/stream.rs#L98-L123
[cursor-values]: https://github.com/apache/datafusion/blob/55.2.0/datafusion/physical-plan/src/sorts/cursor.rs#L169
[merge-seating]: https://github.com/apache/datafusion/blob/55.2.0/datafusion/physical-plan/src/sorts/multi_level_merge.rs#L504-L521
[merge-split]: https://github.com/apache/datafusion/blob/55.2.0/datafusion/physical-plan/src/sorts/multi_level_merge.rs#L570-L625
[attached]: https://github.com/apache/datafusion/blob/55.2.0/datafusion/physical-plan/src/sorts/multi_level_merge.rs#L714-L752
[topk]: https://github.com/apache/datafusion/blob/55.2.0/datafusion/physical-plan/src/topk/mod.rs#L452-L829
[topk-fields]: https://github.com/apache/datafusion/blob/55.2.0/datafusion/physical-plan/src/topk/mod.rs#L113-L135
[partition-topk]: https://github.com/apache/datafusion/blob/55.2.0/datafusion/physical-plan/src/topk/mod.rs#L1261-L1469
[rank-topk]: https://github.com/apache/datafusion/blob/55.2.0/datafusion/physical-plan/src/topk/mod.rs#L1525-L1818
[join-build-state]: https://github.com/apache/datafusion/blob/55.2.0/datafusion/physical-plan/src/joins/hash_join/exec.rs#L2149-L2158
[join-build]: https://github.com/apache/datafusion/blob/55.2.0/datafusion/physical-plan/src/joins/hash_join/exec.rs#L2230-L2287
[join-data]: https://github.com/apache/datafusion/blob/55.2.0/datafusion/physical-plan/src/joins/hash_join/exec.rs#L194-L223
[join-end]: https://github.com/apache/datafusion/blob/55.2.0/datafusion/physical-plan/src/joins/hash_join/stream.rs#L625-L631
[join-report]: https://github.com/apache/datafusion/blob/55.2.0/datafusion/physical-plan/src/joins/hash_join/stream.rs#L280
[replay]: https://github.com/apache/datafusion/blob/55.2.0/datafusion/physical-plan/src/aggregates/single_stream.rs#L283-L306
[rust-drop]: https://doc.rust-lang.org/reference/destructors.html#destructors
