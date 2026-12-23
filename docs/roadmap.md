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
