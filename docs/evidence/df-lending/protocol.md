# Fixed-budget recall protocol

Run one fresh non-root K3s pod per CPU quota of 1, 2 and 4, in order,
on the same node. Use 768 MiB per pod, swap off, one executable and
the same two workers. Do not force kernel memory pressure. Check the
binary, limits, restarts and memory events. Remove each pod after use.

Use DataFusion 55.2.0. Test a host reservation schedule with a 128 MiB
budget. A holds 4 MiB and asks for its 32 MiB floor after B starts.
B requests 110 MiB, except the 88 MiB fit control. B materializes
32 MiB of disposable scratch when admitted. The worker must drop
scratch and shrink its own reservation before acknowledging a return.
Only a timely, sufficient return can pay a recall. Check the actual
balance again before admitting A. Record 250 ms as the admission
deadline from the recall signal. Wait for late cleanup separately.
Do not count a cancellation as a successful pair.

Compare direct greedy sharing, IOx with two 32 MiB slots, a queue that
uses the initial B forecast, and a Savu ledger host that checks each B
increment and previews A's reserve. Defer an unsafe borrower, undoing
provisional grants before retrying after A finishes. The host chooses
the return assumption. It is not inferred by the ledger.

Use one pair per policy per case and four rounds per pressure case.
Rotate policy order. The pressure cases reserve 8 MiB outside the pair
for a producer that rewrites a fixed ring throughout all four rounds.
Run a small and a larger single-partition Int64 GROUP BY on admitted
paths with independent child pools. Check every group, all final
balances, typed capacity refusals, both cgroup counters and timings.
Host grants are inputs. SQL demand need not reach its grant.

Predictions for the ledger host:

- Exact return of 14 MiB pays the baseline recall. A known zero return
  calls for deferral. With 8 MiB already charged, the threshold is 22 MiB.
- A 13 MiB return, a 300 ms delay, and 1 MiB intervening growth should
  break the 32 MiB promise. Preserve these as failed promises even when
  the host correctly declines to grant more.
- Underestimates of 10%, 25%, 50% and 100% should be caught at the next
  growth request. With a 25% underestimate and no return guarantee, undo
  82.5 MiB before queuing. Cancellation drops the whole active grant.
- Fixed slots should preserve A by refusing oversized B requests. A
  forecast-only queue may admit an underestimated borrower too soon.
  Compare completions and missed promises separately. No speed ranking.
