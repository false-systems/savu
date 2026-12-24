# Open research and engineering questions

[Savu](../README.md) · [Research index](research.md) · [Architecture](architecture.md)

These are questions and possible tests. They do not describe released
features or a delivery schedule.

## Where Savu is headed

The current library imports DataFusion types. A possible architecture would
separate engine adapters, a common account of memory promises and sources
of physical observations. A host would retain control of queueing,
eviction and cancellation. The test of that separation is a second engine
using the same accounting rules without linking DataFusion or Ahti.

## A possible boundary between engines and hosts

This is a design proposal. The existing [adapter](integration.md#datafusion-reservation-growth)
uses DataFusion types throughout. A second adapter would have to pass
the same tests with no DataFusion dependency.

| Responsibility | Candidate contract | First check |
| --- | --- | --- |
| Engine adapter | Declare whether a growth request can fail, when it occurs relative to allocation and which owner returns the reservation. | Replay the [paired query](datafusion.md#the-same-query-at-two-revisions) with both a refusal and a retained output. |
| Admission library | Account for a provisional promise exactly once. Commit it on acceptance and return it on refusal. Keep physical growth distinct from the lifetime of a logical reservation. | Replay the [shared pressure scenarios](verification.md#agreement-checks) with two callers and a rejected parent grant. |
| Host | Own background allowances, waiting, cancellation and cache policy. Transfer responsibility for retained output and in-flight reads explicitly. | Drop the query while a slice, cache entry or read still owns data. Check the last release in each account. |

An adapter that first observes a request after allocation can report it
but cannot promise refusal before that allocation. The [footer study](q0-metadata-result.md)
gives a smaller case for testing a pre-allocation decision. Track decoder,
cache and reader ownership separately before generalizing the interface.

## What would change an admission decision?

| Open question | Evidence so far | Useful next comparison |
| --- | --- | --- |
| Can an operator bound growth before allocation? | [The pressure audit](pressure-audit.md) records allocation before the pool could refuse. | Compare allocation and reservation order for a bounded operator across batch sizes. Include a refusal control. |
| Can the host predict the entire query? | [Plan coverage](coverage-map.md) and [ownership holdouts](query-ownership-result.md) identify missing inputs. | Freeze the supported shape, cost components and refusal rule before trying a new plan. Check work and response separately. |
| How much physical room is enough? | [Worker waves](query-wave-result.md) separated allocation forecasts from changes in Linux charge. | Measure the error envelope across allocators, sibling activity and changing limits. Test the [physical theorem's premises](pressure-verification.md#conditional-physical-charge-bound). |
| When is telemetry worth its cost? | A [size-only queue](ahti-size-result.md) performed well with headroom. [Background pressure](ahti-pressure-result.md) changed the comparison. | Vary competing growth at fixed workload and compare against fixed concurrency and size estimates. Report throughput, failures and wait times together. |
| Can retries make progress under contention? | [One waiter](ahti-recheck-result.md) benefited from a second release decision. A Rust test covers wakeup of multiple waiters. | Compare fairness, timeouts, lost scratch and CPU contention under sustained load on a real host. |

The earlier [query roadmap](query-memory-roadmap.md) explains why work,
input ownership and delivery need separate checks. Follow its later
[experiments](research.md#admission-and-query-memory) before treating a
historical next step as open.

## Can an idle query lend its allowance?

The [IOx study](evidence/iox-pool/README.md) demonstrates the cost and
benefit of a fixed allowance. The [K3s ledger experiment](df-admission-result.md)
used known peaks and workers that could wait independently. The studies
leave open whether a host can reuse idle capacity and still honour a
small query's memory promise when it returns.

The [host lending experiment](df-lending-result.md) tested scripted
grants and disposable host scratch before SQL. A queue that checked
each increase completed every non-cancelled pair. Lending allowed
earlier starts in some cases, with missed promises when a return
assumption failed. The next comparison needs the same queue and a
borrower holding live operator state during recall. Define an end-to-end
latency target for each class and count deadline misses alongside
completions. A request to spill alone establishes no return deadline.

For a matched comparison, keep the engine revision, worker count, total
budget, input order and arrival schedule fixed across direct DataFusion,
a conservative peak queue, the IOx per-query pool and the Savu ledger
host. Include an idle slot and a zero-allowance control. Report refusals,
completions, timeouts and wait times separately for each query class.

| Proposed experiment | What to check |
| --- | --- |
| Isolation | Submit short queries before and during a large aggregation. Can the short queries still obtain their promised bytes and finish on time? |
| Lending | Let a large query borrow idle capacity. Ask for it back while the borrower still holds its buffers. Record when capacity actually becomes reusable. Include a borrower that cannot release, spill or be cancelled in time. |
| Prediction error | Compare known peaks with estimates reduced by 10%, 25%, 50% and 100%. Record which requests stall or fail after admission. Treat a zero estimate as a separate control. |
| Sustained pressure | Repeat mixed arrivals on K3s with background ingestion and retained allocator memory. Record pool balances, cgroup charges and memory events separately. Check whether the physical guard can observe ancestor limits before claiming physical admission. |

Define the return deadline before testing. A ledger cut records a
decision. The host must show that the promised capacity is available
by the deadline. A missed deadline counts even if both queries later
finish.

## What Savu does not do yet

The ledger has fixed consumers. It cannot register new owners at runtime,
execute a reclaim decision or cancel a query. It does not derive capacity
from `memory.max` or automatically feed snapshot debt into the ledger.
There is no eBPF component. A future host policy would have to distinguish
a requested release from an acknowledged, measurable recovery.

The [admission design](memory-admission.md) describes the additional
ownership and fencing needed for coordination between nodes. The current
library operates within one host. The [verification boundary](verification.md)
also leaves proof of correspondence to Rust open.
