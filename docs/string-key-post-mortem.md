# Post hoc: physical fit did not establish guard admission

This note is **post hoc** to the observed refusals and was finalized after all
27 scheduled attempts. It does not change
[the frozen derivation](string-key-derivation.md),
[the predictions](string-key-prediction.md), the witness rule or any setting.
The individual observations are in [the result report](string-key-result.md).

## What failed, and what did not

All three attempts at the largest varying-length case reached the predicted
witness, then encountered a cooperative physical-pressure refusal. Each
witness's R and residual interval matched. That is support for the
**observed prefix arithmetic**, not successful
completion. The frozen rule makes a refused run's full-run verdict undecided.
There is no validated held result in its forced end sample: that sample follows
error cleanup. The successful-path pool peak and result-size predictions are
therefore not tested to completion.

The inadequate judgment was **capacity preflight**. Comparing the named physical
footprint plus input and margin with 4 GiB, and the logical reservation peak
with 3 GiB, did not establish that the unchanged guard would allow completion.
The missing term was the guard's outstanding promises. This is not a change
to the source-derived Utf8 container inventory or its capacity arithmetic.

## Read from source

These Savu citations refer to the measured source at
`73f0ef039a95b02ad1711c28d2570e9b616f4162`. The pressure implementation was not
changed in this session. The diagnostic was extended before preregistration
and remained unchanged after that push.

- [`PressureGuard::observe_status`, `crates/savu/src/pressure.rs`](../crates/savu/src/pressure.rs),
  lines 198–220: available room is observed remaining room minus the configured
  margin, then minus outstanding `pending` promises, with saturating subtraction
  at lines 213–214. `PressureStatus` lines 41–52 explicitly distinguishes this
  from the logical pool's capacity and allows the limiting observation to come
  from an ancestor cgroup.
- `PressureGuard::reserve_with`, same file, lines 177–195: a request larger
  than that available room is refused at lines 183–188.
- `PressurePool::try_grow`, same file, lines 308–322: the guard check precedes
  the inner pool request. Successful promises transfer to reservation ownership;
  `PressurePool::grow`, lines 285–297, and `shrink`, lines 300–305, make that
  lifetime explicit. They are not retired merely because observed memory rose.
- [`ProbeLimits::from_profile`, `admission_boundary.rs`](../crates/savu/examples/admission_boundary.rs),
  lines 196–208, and the probe setup at lines 286–310: the unchanged scale profile
  uses a 4 GiB cgroup, 3 GiB inner pool and 64 MiB guard margin, with the pressure
  wrapper still enabled.

The pinned DataFusion reservation update remains after the input batch
([derivation S9–S10](string-key-derivation.md#pinned-source-index)). From the
frozen B arithmetic, the final table-growth accounting increment is
`(100b + 124064) − (72b + 124064) = 28b`, or **469,762,048 bytes** at this size.
This derived increment agrees with the requested amount in the refusal logs.

## Inferred explanation and its limit

The source establishes a second admission constraint that the simple physical-fit
comparison omitted: enough observed headroom must remain **after** subtracting
outstanding promises and the margin to cover that next request. Already held
memory and still-outstanding promises can both contribute to the check. Merely
fitting the allocator footprint below 4 GiB does not imply permission to grow.

The log records requested and available bytes at refusal. The ordinary sampler
does not capture the guard's exact simultaneous observation, pending count and
selected ancestor at that call. Consequently, this report does not substitute
a nearby cgroup sample and claim an exact reconstruction of the internal check.
Its exact observation/ancestor decomposition remains unknown.

## Would a written alternative have been right?

None of the four main numerical alternatives addressed this omitted guard
condition. Adding 184 fixed header bytes to the container inventory, choosing
a vector-reallocation endpoint, selecting the preceding table event, or comparing
end growth with retained capacity would not establish guard admission. The
capacity preflight had no prewritten alternative accounting for outstanding
promises. That is a gap in the procedure, not a reason to invent a successful
alternative after seeing the result.

The requested limits and guard were kept unchanged. The remaining scheduled
attempts were not retries, and there was no tuning or replacement run. No
implementation fix or enforcement design is proposed here.
