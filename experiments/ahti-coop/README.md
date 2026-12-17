# One Savu guard for Ahti and a background worker

[Results and timelines](../../docs/ahti-coop-result.md) · [Original pressure study](../ahti-pressure/README.md)

## Reproduce the analysis

From the repository root with Python 3.11+ and sha256sum, run

```sh
d=experiments/ahti-coop
e=docs/evidence/ahti-coop
sha256sum --check "$e/manifest.sha256"
python3 -B "$d/test_coop.py"
python3 -B "$d/replay_coop.py" "$e" | cmp - "$e/report.json"
python3 -B "$d/timeline.py" "$e" | cmp - "$e/timeline.svg"
```

The live run uses the [same Linux layout and build](../ahti-size/README.md#run-on-the-original-linux-layout)
and [preflight checks](../ahti-pressure/README.md#live-run) as the
previous pressure study. Keep the driver running until the service stops.

```sh
python3 -B experiments/ahti-coop/run_coop.py
```

The driver starts an isolated systemd user service with a 6 GiB limit and
swap disabled. It verifies the three processes in that cgroup, pins the
same CPU sets, loads a disposable store of one million rows and runs
a warmup. Set `run` to the directory printed on the first line. To
analyze a fresh run without replacing the archived evidence, use

```sh
out=$(mktemp -d)
mkdir "$out/ahti-coop" "$out/ahti-pressure"
cp docs/evidence/ahti-pressure/build.json "$out/ahti-pressure/"
cp "$run/build.json" "$out/ahti-coop/"
gzip -nc "$run/trials.jsonl" > "$out/ahti-coop/trials.jsonl.gz"
python3 -B experiments/ahti-coop/replay_coop.py "$out/ahti-coop" > "$out/report.json"
python3 -B experiments/ahti-coop/timeline.py "$out/ahti-coop" > "$out/timeline.svg"
```

## Scheduling

Each burst uses four closed-loop clients, four requests each. A request
counts distinct payloads in the first 131,072 records. The query estimate
is 144 MiB in a 256 MiB logical pool, so SQL runs serially. The dispatcher
requests a fixed 224 MiB physical permit for each query through the end
of its HTTP call. There is no reuse credit. The guard sets a growth
window 512 MiB above its initial kernel reading before either side starts.

At one second a second thread asks a separate process to touch one byte
per page in a private anonymous 384 MiB mapping. The policy controls
when that thread can send the command.

* **Independent** sends it immediately. Only SQL uses Savu.
* **Shared** requests a 384 MiB permit first. Both threads retry refusals
  after 25 ms. Each can acquire the next available permit.
* **Priority** also asks SQL to yield from the scheduled worker request
  until the worker has its grant. A running query keeps its permit.
  After the grant, the guard again decides every SQL attempt.

One lock serializes the request and response on the guard socket.
Neither SQL nor mapping runs under that lock. The guarded worker keeps
the permit until the mapping closes. This deliberately conservative
choice can count materialized bytes in both Linux charge and pending
promises. The two estimates already sum to 608 MiB.

We retain the five-second observation point from the previous sudden
pressure test. This time the driver keeps offering work after five
seconds to measure joint completion. The mapping remains until five
seconds or one second after the last page is touched, whichever comes
later. A delayed worker can therefore hold pages for less time than
the control. New attempts stop at 45 seconds. In-flight work drains.
Policies rotate across three blocks with 15 seconds of rest per burst.

## Evidence

Each line of `trials.jsonl.gz` describes a burst, followed by one final
health record. Times are monotonic microseconds and memory is in bytes
unless specified otherwise.

* `window` contains the initial charge and guard allowance. `trace`
  records time, current, anonymous and file bytes at roughly 5 ms
  intervals. A crossing requires a sample strictly above the window.
* `events` records start time, end time, bytes requested (zero on
  release), and the guard reply. IDs 0–15 are SQL, 16 is the worker.
  A `yield` is a host decision. A `wait` includes the pending total
  and available bytes reported by Savu.
* `moves` contains the mapping and unmapping records. Each has the
  target MiB, start and end times and anonymous bytes before and after.
  The worker records start just before calling mmap. An empty list
  indicates a timeout. Worker delay includes scheduling and socket
  overhead. `idle_before_grant_ms` runs from the later of worker due
  time and the last SQL release until the worker grant.
* `jobs` records queue entry, dispatch, HTTP interval and status, and
  completion after release. `correct_5s` counts correct replies by
  five seconds. `started_5s` counts dispatches before five seconds.
  SQL queue p95 includes only dispatched calls.

Replay checks identities against the original build, the rotated schedule,
server and memory counters, admission order, outstanding bytes, worker
charge changes and timing. It reconciles SQL statuses with Ahti metrics.
The live client checks actual answer values. The archive cannot establish
the precise kernel reading behind a grant, reconstruct SQL answer bodies,
or exclude peaks between samples.
