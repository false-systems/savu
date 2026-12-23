# Savu · Codex Open Source Fund

Working application draft for maintainer review. No submission has been
made. Use the [fund application](https://openai.com/form/codex-open-source-fund/)
and confirm the applicant, repository role and requested credits before
submitting. The [maintainer programme](https://openai.com/form/codex-for-oss/)
has a separate form for public repository and maintainer details.

**Project** — [Savu](https://github.com/false-systems/savu), Apache-2.0

## Project and public benefit

Savu is an independent False Systems research project and an open-source
Rust library for memory admission in analytical systems. We study when a
host can start work while honouring memory promises already made to
queries and application values.

Our first integration uses Apache DataFusion and Arrow. We have run
experiments on instrumented builds of Ahti, our first host, comparing
engine reservations, allocator reuse and Linux cgroup charges during SQL,
writes and response delivery. Ahti supplied a real server workload.
Independent adoption is still limited. We have no broad deployment claim.

The repository includes a Lean model of memory promises, shared scenarios
for Lean and Rust, replayable measurements and counterexamples. We found
that a simpler queue can outperform a pressure-aware policy with ample
headroom. We also observed a guarded aggregation running out of memory
before its first query reservation. These limits guide the next work.

## How we would use API credits

We request Codex API credits for public maintenance and validation work.
We would use them to review changes between pinned and current DataFusion
and Arrow sources, propose small regression fixtures, check experiment
reports against archived results and flag changes in the assumptions of
the Lean model. We would also use Codex to prepare focused upstream
patches and documentation for human review.

We would measure progress by the cases independently replayed, differences
confirmed by maintainers, and proposed tests that run without Savu or
Ahti. Deterministic checkers, Rust tests and Lean builds would remain the
acceptance criteria. No private host data is needed.

## Supporting material

- [Experiment catalogue](../research.md)
- [Proof scope and shared checks](../verification.md)
- [Candidate upstream tests](../datafusion.md#possible-upstream-tests)
