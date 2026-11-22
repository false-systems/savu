# Pressure admission verification

The first proof milestone covers the **model** of cooperative physical-growth
admission, not the Rust binary or Linux. It is independent of the older ledger
and settlement proofs. No ledger rules, production admission behavior or release
dependencies change in this milestone.

## Model and correspondence

`spec/Savu/Pressure.lean` models a policy, observations, decisions and transitions.
Each observation supplies finite ancestor `(current, maximum)` readings, a
completeness flag, age and future-timestamp status. The minimum remaining room
is capped at `u64::MAX`, matching representable Rust observations. An empty list
of finite limits is unavailable, not unlimited. The model does not prove that
the reader discovered every ancestor or that sequential readings were atomic.

The state has a poison flag and three counters:

- `pending`: the production guard's aggregate promise counter.
- `owned`: ghost total of valid application permits and committed query promises.
- `flight`: ghost total acquired before a parent-pool outcome is resolved.

These are **aggregate** ghost accounts, not per-owner identities or a new Rust
API. The model does not prove Rust ownership, prevent arbitrary misuse of the
DataFusion trait, or establish per-owner noninterference. `commit`, `rollback`
and `release` require enough bytes in the corresponding ghost account; legal
Rust ownership determines which caller may perform them. Invalid model releases
leave the state unchanged, but this is not a promised Rust error-handling API.

| Model transition | Rust correspondence |
|---|---|
| `begin observation n` | Guard checks observation and adds a provisional promise under its mutex. |
| `commit n` | A returned application permit owns the promise, or successful parent growth transfers it to the DataFusion reservation. Pending is unchanged. |
| `rollback n` | Dropping the provisional permit after parent refusal removes only that amount. |
| `release n` | A permit drops, or the adapter releases its promise after the parent shrinks. |
| `force n`, then `commit n` | Infallible DataFusion growth is accounted but bypasses admission checks. |
| `poison` | New guard admission refuses; releases and infallible growth remain possible. |

A parent call can block or interleave with any number of other operations
between `begin` and `commit`/`rollback`. Likewise, logical shrink can precede
physical-promise release: the old promise stays accounted until release. The
model does not pretend the logical and physical pools share an atomic update.
Parent pool correctness and mutex linearization are assumptions, not proofs here.

## Proved statements

`spec/Savu/PressureFacts.lean` proves:

- **Positive-grant safety:** an accepted `n > 0` satisfies
  `current + pending_before + n + allowance ≤ maximum` for every observed finite
  ancestor. Zero is deliberately excluded: saturated subtraction can accept
  zero when already over the limit.
- **Acceptance checks:** accepted guard requests have valid policy, a complete
  nonempty observation, a nonfuture timestamp within the age bound, unpoisoned
  state and sufficient observed room. This also establishes fail-closed behavior
  by contraposition.
- **Exact aggregate accounting:** `pending = owned + flight` is preserved by
  each transition and every finite sequence, including bypasses and poisoning.
- **Refusal neutrality:** failed guard admission changes no accounts.
- **Rollback and release:** the appropriate amount is subtracted exactly;
  rollback preserves all committed ownership, and release preserves provisional
  ownership. This is subtraction from the current state, not restoration of an
  old snapshot that could erase interleaved grants.
- **Handoff:** committing changes no pending total.
- **Arithmetic boundaries:** positive checked grants fit even within `u64`.
  Infallible growth is accounted, but its `u128` representability theorem has an
  explicit `pending + n ≤ u128::MAX` premise. Unbounded Lean naturals do not prove
  that arbitrary unchecked Rust operations can never overflow.

Every exported pressure theorem is listed in the existing standard-axiom audit.
The gate rejects `sorryAx` and additional axioms; environmental assumptions must
appear as explicit hypotheses, not new axioms.

## Tested agreement with production Rust

`vectors/pressure/admission.json` is replayed by the executable Lean model and
`crates/savu/src/pressure_vectors.rs`. The latter calls the real `PressureGuard`,
`PressurePool`, `MemoryReservation`, `GreedyMemoryPool` and cgroup headroom
reader. It does not implement a second admission formula in Rust.

The nine scenarios use a fixture policy of 10 bytes allowance and 1000 ms
maximum age. Fresh/stale fixture ages have margin for real reader latency; exact
age-boundary arithmetic is covered by the general proof, not a timing-sensitive
test. Counts above `u64::MAX` use decimal strings in expected pending totals.
The large DataFusion-reservation case exercises the supported 64-bit hosts.

The parent-pool test wrapper can inject an application grant after the real
adapter has acquired its provisional promise, before the parent accepts or
refuses. The scenario checks intermediate counters as well as final outcomes.
Other cases cover ancestor tightening, split/shrink/drop, retained kernel charge,
incomplete/stale/future observations, empty limits, zero-growth differences,
infallible growth and poison recovery. Every scenario must release all owners.
The Rust checker is itself tested against deliberately wrong expected totals.

This is conformance evidence, **not formal equivalence between Lean and Rust**.
Real mount discovery, threads, allocator retention and Linux pressure remain
covered by the existing unit and real-system tests. This milestone does not
repeat or reinterpret the existing pressure-run results as a proof.

## Gate and limitations

`sykli run sykli.json` builds the proofs and axiom audit, runs both Lean vector
executables, and runs Rust formatting, Clippy and tests. The shared vector file
is an input of every compiling Rust task, including Clippy, because it is read
with `include_str!`. Both readers fail on missing/empty scenarios or mismatches.

## Conditional physical-charge bound

`physical_charge_bounded` extends the observed positive-grant theorem with
explicit environmental hypotheses. For each observed finite ancestor, let:

- `C`, `M`: its observed charge and limit;
- `P`, `N`: existing promises and the newly accepted positive request;
- `E`, `U`, `D`: upper bounds on observation error, unmanaged growth and limit
  contraction over the interval being considered;
- `A`, `L`: actual charge and actual limit at the later instant.

The theorem proves `A ≤ L` given `A ≤ C + P + N + E + U`,
`M ≤ L + D`, and `E + U + D ≤ allowance`. This names where operational
headroom goes instead of treating a freshness threshold as a bound on bytes.
It applies separately to every observed ancestor; sibling growth belongs in its
unmanaged-growth bound. Later grants must be included in the growth envelope or
excluded from the interval. Premature permit release, unbounded allocator
retention growth or a sufficiently large limit reduction invalidates the premises.

The theorem is audited for standard axioms. It does not measure those bounds,
prove that an arbitrary host satisfies them, or establish a temporal invariant
for every interleaving. Equality with a limit also does not promise allocation
success. The existing shared admission vectors remain unchanged because no
admission rule changed; the new statement composes the existing rule with
explicit physical assumptions.

Not proved: unconditional actual physical memory usage, a global always-under-limit invariant,
unconditional OOM prevention, allocator reclamation, starvation freedom, or
multi-node behavior. The positive-grant theorem deliberately refers only to
the observations used at admission; the conditional physical theorem does not
remove its environmental assumptions.

The [adversarial audit](pressure-audit.md) demonstrates why these assumptions
matter: an input buffer can be correctly admitted, then DataFusion can allocate
unbounded-by-the-guard grouping state before requesting any query growth. Those
bytes are outside the promised growth and exceed the fixture's allowance. No
query grant exists to which positive-grant safety could apply; the input grant's
later physical-charge premise also no longer holds. The OOM does not invalidate
the theorem, but rules out using it as an unconditional runtime guarantee.
