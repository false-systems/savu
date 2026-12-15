# One host with an outstanding response

Use the [previous policy](../query-enforcement/plan.md) for all requests.
Record the [prediction schedule](predictions.json), code, executable digest
and gate inputs locally before running any case. The archived worker and
gate files in baseline preserve the previous freeze. Compare Python and
Rust forecasts before the first measurement.

## Schedule

Use one finite host pool per process. Execute A and encode its response,
drop work, clone the admitted response and drop its original reference.
Keep the last reference in the client thread through the contenders' joins.
In the early-release control drop it before they start. Each contender
uses its own thread, the same host and the same forecast B. For races,
start both from one barrier. Retain every winning response through both
joins. Drop the client's reference, then retry one refused B once on a
new thread while keeping any winner's response. Drop the retry response,
then the winner. Check host reservations after each transition.

T is the work plus response forecast for B. H and R are the response
reservations for A and B. While A is held, expect a refusal at H + T − 1
and admission at H + T. For two requests at H + T, exactly one can fit.
Even a serialized second attempt faces the first winner's retained R.
Allow either winner. On releasing A expect a successful retry if T plus
the remaining response reservation fits the host. Include these controls.

* Drop A early with the same host budget as the exact case.
* Use a loose guaranteed domain for A. Reserving only its actual payload
  alongside T should be insufficient. Reserving its full bound should work.
* With H smaller than R, a winner's retained response should keep a retry
  out even after the original client releases A.
* Keep the budget one byte below T. Releasing A should still leave B out.

Use sorted inputs of eight copies per key, non-null Int64 COUNT, no spill,
one partition. Use 114,688, 229,376 and 458,752 groups for B, and the same
dimensions for A except for the loose variant with 65,536 groups and a
120,000-key bound. All requests use the same Rust admission and SQL path.
Only the schedule and host budget change. A and B never execute SQL in
parallel. The overlap is between live client responses and query execution,
and between competing admission requests.

## Checks and measurement

Require correct results, exact engine reservation peaks and output buffer
capacities, finite engine limits and a zero final engine balance. At factory
entry, output and encoding check the full grant plus all earlier live
responses. Require no construction, SQL or encoding on refusal. Require
the predicted sequence of host balances and zero final reservations.
Expect cumulative live Rust allocation growth from before A admission
through final release to stay within the shared budget. Individual work
peak readings are cumulative high-water marks from that same window.

Record cumulative cgroup peaks after A, after the contenders, and at the
end. Report differences from the host budget descriptively. A fresh
systemd user service gets zero swap, 64 MiB above the rounded logical
budget and a 300 s timeout. Require correct isolation and zero OOM kills.
The linux-dev VM is unavailable. Use native x86-64 Linux. Run each case
once, in order. Stop on invalid telemetry or failure of the first control.
Keep all other misses. These measurements cannot establish a physical
limit or the frequency of a particular thread interleaving.
