# v2 holdout, local prospective plan

Created after the nine ownership cases. All nine matched construction,
one-clone, plan-capacity and owner-count predictions. Holding one clone
added 57,400 bytes at the work peak and early release reversed it. Sorted
keys still changed the peak. Transfer only the input term.

On x86-64 Linux, for the v1 pushed Int64 batches, let B be ceiling rows
over batch rows and C be max(4, next power of two of B). Add 240B + 40C to
the v1 work estimate, preserving the original 2 MiB allowance, all engine
and output terms and the 100% policy. This is an estimate. A retained
second list would add another 56B per the component experiment. Internal
overlap, sorted growth and physical charges remain open. No fitted residual.

Run the seven cases once in predictions.json order, no retries. The first
case is the control. Stop on control failure or invalid evidence. All other
model misses remain in the schedule. Forecast before reading fixtures.
Use the same worker binary and isolation policy as the ownership round,
calling v1 measure with the larger grant, without the ownership probes.
Restore v1's sampler. Directly validate the output, plan, grant, isolation
and final balance. The gate does not run this manual schedule.

Expect completion and no excess for work, combined Rust peak, engine
reservation, result capacity and response payload. Any excess fails that
forecast. Compare v1 on the same recorded traces as a reference only.
Expect at least one v1 work miss among one-past and many-small. The v1
counterfactual does not measure how a smaller actual grant would behave.
Neither the process counter nor passing holdouts prove a named allocation
or provide a physical bound.
