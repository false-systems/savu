# Whole-query ledger template

State the query tier, purpose and scope at the top. Record one environment
per report. Limit the claim to the exact file, path, partitions and limit
used. State the control limits separately.

## Observed

- Query and input identity. Include size, ETag, digest and footer validation,
  as applicable. Record the acquisition cap and when the values became known.
- Engine, file reader, dependencies, target, toolchain, allocator and host.
  Record path options, batch size, parallelism and the physical tree.
- Recorded sources and prior evidence. Separate planning, unsampled
  correctness checks and scheduled runs.
- Accounting window, governor, cgroup, swap, and starting cache state.
- Freeze commit, hashes, gate receipt, and each scheduled attempt and outcome.

## Proved or derived

| Holder and path | Owner and attribution | Birth, handoff and teardown | Pool declaration and order | Contract term | Formula or missing dependency and source lines | Pre-run status | Frozen witness | Final status |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| [One holder] | [Original owner and owner changes] | [When bytes first become live and when the final owner drops] | [Before allocation, after allocation, or none] | [Consumer commitment, step, retained charge, margin, or none] | [Named bytes, formula and source lines, or dependency] | [Derived, conditional on the file, measured only, or missing] | [Direct effect, buffer identity and capacity, oracle, named counter and limit, or unobservable] | [Derived and matched, conditional on the file and matched, observed only, undecided, contradicted, or missing] |

Inventory metadata and caches, I/O and pending work, pages and decode,
scratch, batches and handoff, expressions and state, output and collection,
plan and runtime, allocator, kernel and process background. Include phase
overlap and any error or cancellation path in scope.

Classify each bound input as fixed by settings, available in the separately
acquired and validated footer, first available while reading, or undetermined.
For inputs revealed while reading, record whether the check can complete
before the allocation it governs. Label footer-derived bounds as conditional
on the file. Count distinct backings once and identify every holder. A retain
charge covers the original owner through the last holder. Cite any existing
rule used to move the charge. Record whether teardown and attribution can
be witnessed for both Arrow buffers and I/O.

For each exact check, identify the observation that can show agreement or
contradiction. For a whole-process change, specify its native baseline and
witness uncertainty. Use consistent, contradicted, or undecided. A shortfall
can contradict only when unrelated frees and missed peaks are excluded by
the witness and baseline. Record the cgroup channels as observations.

## Unknown

List every unbounded or undecided holder. Give the scope of any sized
observation, ordered by bytes when the values are comparable, and identify
the allocations the number cannot attribute. A size first measured here
cannot serve as an independent prediction for these attempts.

## Blocked

Record stop conditions, the exact blocked attempt or gate, and the resume
point. A refusal or kill yields a partial prefix. Any missing, observed-only
or undecided holder keeps the whole-query tier at **no bound**.
