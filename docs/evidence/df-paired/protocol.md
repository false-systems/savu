# Paired GROUP BY protocol

Exploratory extension of the last-two-rows fixture. Both revisions use the
same source. Each process runs one round of the matrix. Collect three
rounds per revision on local K3s when available. Run a host smoke round
first. Keep incomplete rounds separate. No timing comparison.

- Repeat the single query at 9 MiB in each order.
- Run a new-key-last peer, then each target at 18 MiB, serially.
- Pause that same peer immediately after a successful reservation takes
  it to at least 7 MiB. Run the entire target query while it holds that
  grant. Resume the peer after the target finishes. Try both target orders
  at 18 MiB and the larger duplicate-last target at 26 MiB.
- Release two prepared plans together at 18 MiB. Reverse which thread
  runs the duplicate-last input. Report actual overlap, including zero.
  Do not assume a winner.

The serial and 26 MiB cases should return every result. From the earlier
isolated peaks we expect the 9 MiB and held 18 MiB cases to admit the new
key last and refuse the duplicate last. These are predictions, never
acceptance criteria. Record the actual grant held. A difference at the
same held amount is the main comparison. A changed plan, wrong output,
leaked grant, untyped error or synchronization failure invalidates a run.
Use one partition per query and no spill. Record pool bytes independently
of container memory. No intentional OOM or interference with other pods.

## Host fallback

K3s could not schedule the temporary pod because its Cilium agent was
not ready. The host smoke tests had already finished. Use the same
physical node with separate transient user services, a one-CPU quota,
768 MiB memory.max and swap disabled. Run three rounds per revision
in alternating pairs, record the cgroup high-water mark for the whole
matrix and keep all rows. This run cannot establish pod behaviour.

## K3s retry

After the network agent recovered and the taint cleared, repeat the same
six matrices in a single temporary pod. Check the existing binary hashes
inside the pod. Use the same limits and order as on the host. The pod's
memory peak and events accumulate across transfers and runs. Keep these
observations separate from the host measurements.

## Interrupted capture

The local client exited with status 143 while receiving pinned round 2.
The partial CSV ends after the first held case. It lacks the final
cgroup counters. Preserve this prefix under pod/incomplete and exclude
it from complete-round counts. The pod had no restart, no active test
process when checked, matching binary hashes and zero OOM events. Repeat
pinned round 2, then finish pinned round 3 and upstream round 3 in that
pod without restaging the binaries. The cause of the interruption is
unknown.
