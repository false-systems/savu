# Input-consumer stage: source-only stop report

PR #11, experimental-input-consumer. Starting commit:
a813df4fff3fcbd1a30840e1b6e1995cc86e87cc.

## Observed

The new branch inherits docs/program-log.md and frozen PR #10 evidence.
All nine Stage 5 and 13 Stage 1 manifest entries matched. No evidence was copied
or recreated. PR #10 is already merged; its branch was not changed.
Only the new draft PR was opened. Nothing in this continuation was merged,
published or deployed.

No Stage 6 query, unit-test fault experiment, control or measurement ran.
No attempt directory was reused. There are no new per-run tables because no
attempt exists. The requested comparisons are marked not attempted in
[input-consumer-prediction.md](input-consumer-prediction.md), which is not frozen.

## Proved or derived

The [derivation](input-consumer-derivation.md) cites the inherited source and
unchanged Lean definitions. Original input and all owned copies coexist.
For the varying Utf8 case at 16M groups, their named payload is 896007748 bytes.
An input consumer with factor 1 must cover at least that many bytes at overlap,
regardless of how its peak and fixed part split the charge.

The existing model retains that charge until the input consumer has no holdings.
Copied input remains alive during aggregation. The aggregate-only query charge
at its final reservation is 3334485068 bytes. With the existing 67108864-byte
margin, the minimum ledger requirement is 4297601680 bytes.

That is 2634384 bytes above 4 GiB, before extra metadata.
It is 4131929 bytes above the unchanged first variant's requirement.
Therefore the lower-limit separation requested in prediction (b) cannot be
frozen honestly under the unchanged construction and retained-peak rule.
This is a source-level arithmetic result, not a new Lean theorem or measured kill.

The source orders bulk payload grants before their allocation factories.
Schema and registration overhead can precede those grants. A full-input
step-zero cooperative claim is not established. No input-specific step bound
was invented from the earlier query-wide tolerance.

## What is still unknown

- Complete input metadata capacities, lifetimes and a valid numeric input step.
- A tested second-variant implementation and its retirement ownership boundary.
- The final mapping from engine consumer IDs to two ledger accounts in readings.
  The older instrument exposes IDs, but the first variant's combined format does not.
- Allocator and cgroup readings for the proposed variant. No new physical or
  continuous-safety claim follows from source arithmetic.
- Outcomes of all six requested measurement predictions.
- Charge against sampled peak for the new variant.

The first variant's recorded costs remain unchanged. Its historical varying-16M
charge is 4226360887 against sampled H=2848307591, 48.38% over in each run.
The two capacity series recorded 125.57%–126.27% over, individually, not averaged.
Earlier COUNT+SUM comparisons near 37% use their original baseline and remain
in their reports. These are historical observations, not new comparison runs
or evidence of an optimization.

Repository gates validate the documentation commit using the existing task
inputs. They may execute existing unmeasured unit fixtures. Such a gate is not
a new-variant test, measured control or repetition of an experiment directory.
At stop-report commit 97da88a, all 14 gate tasks passed and 236 declared inputs
verified against that exact commit. The first variant's existing eight
compile-fail checks still passed. No two-consumer implementation check is claimed.

## Blocked

Stop before coding and freezing. The missing decision concerns how the input's
construction peak is treated while its copied buffers remain alive.
There is no approved reduction of a live consumer's peak in the existing model.
Changing the constructor or lifetime/accounting rule to obtain the requested
split would change the comparison. None was selected or implemented.

Present admission, the pressure adapter, host, first experimental variant,
existing Lean files and DataFusion remain unchanged. No new unsafe code.
