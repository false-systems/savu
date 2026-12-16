# Savu admission before an Ahti request

[Results](../../docs/ahti-admit-result.md) · [Earlier delay study](../ahti-delay/README.md)

## Offline replay

From the repository root, use Python 3.11+, sha256sum and rustfmt.

```sh
g=experiments/ahti-admit
y=docs/evidence/ahti-admit
rustfmt --edition 2024 --check "$g/guard.rs"
sha256sum --check "$y/manifest.sha256"
python3 -B "$g/report.py" "$y" | cmp - "$y/report.json"
python3 -B "$g/plot.py" "$y/report.json" | cmp - "$y/admission.svg"
```

Replay checks the order, waits, reservation responses, permit balances,
server counters, sampled charges, cgroup events and final row count.
It trusts the captured guard responses. Each observation of Linux is
separate, so the adjacent sampler reading cannot exactly reconstruct
the kernel reading inside Savu.

## Live run

Use the [scale test prerequisites](../ahti-scale/README.md#run-on-a-fresh-store)
through the timed client build. Use the same plain Ahti and client
executables as the delay study. From the repository root, build the
guard with the Linux feature and launch a dedicated user service.

```sh
g=experiments/ahti-admit
sh "$g/build.sh"
python3 -B "$g/run_guard.py"
```

The first line names the measurements directory. The experiment
uses ephemeral loopback ports and private credentials, discards the
temporary store on exit and stops its own unit. The driver needs to
stay alive through eight blocks. The unit has a 45-minute time limit.
Set `trial` to the measurements directory and use a scratch folder for a
fresh summary.

```sh
out=$(mktemp -d)
mkdir "$out/ahti-delay" "$out/ahti-admit"
cp docs/evidence/ahti-delay/build.json "$out/ahti-delay/"
cp "$trial/build.json" "$out/ahti-admit/"
gzip -n -c "$trial/trials.jsonl" > "$out/ahti-admit/trials.jsonl.gz"
python3 -B "$g/report.py" "$out/ahti-admit" > "$out/report.json"
python3 -B "$g/plot.py" "$out/report.json" > "$out/admission.svg"
```

## Where admission runs

The plain server and the Rust helper share a 6 GiB cgroup with no
swap. The driver verifies both running executables. The client runs
outside that cgroup. The driver is the only SQL caller. It consults
the helper over a private Unix socket before sending a guarded request.
The helper uses Savu's `PressureGuard::try_reserve` with a maximum
observation age of 250 ms. It holds a granted permit until the driver
receives the response, samples Linux and asks it to release the permit.
No query is sent on a refusal. A deferred request retries after 100 ms
for up to about 25 seconds. The driver records a timeout if the last
attempt still lacks room. Unexpected guard errors stop the experiment.

The controller resets its allowance only between serial pairs with no
outstanding permits. At the start of each pair it reads the tightest
observed headroom and checks the limit is 6 GiB. It leaves 384 MiB
available for the pair by setting the allowance to the remaining room
minus 384 MiB. The OS limit is unchanged. The guard checks the full
visible hierarchy at every decision. A rise in total charge of more
than 16 MiB over the baseline leaves less than the requested 368 MiB
for a heavy query. The lookup requests 16 MiB. Both amounts are
experimental estimates. The workload provides no proof of a physical
upper bound. Other clients could bypass this dispatcher.

## Schedule and readings

Load and verify one million rows. After 20 seconds, start eight
blocks. Each block contains four policies. A four-block rotation
balances positions and immediate predecessors within blocks and runs
twice. The first request always passes through the guard and asks for
`COUNT(DISTINCT payload)`. The second is one of the following.

* **Immediate** sends the same query after the common metrics scrape.
* **Fixed** sends the same query 15 seconds after the first response.
* **Guard** submits the same query as soon as Savu grants it.
* **Lookup** requests a guarded lookup of the final ID instead.

The Ahti query pool is 256 MiB with no spill. The distinct counts are
expected to reach the pool limit. The lighter query must return the
correct ID. All pairs have a settling reading after 15 seconds and
at least 18 seconds from the second response to the next baseline.

The compressed trace holds one JSON object per trial plus the final
health check. Each Linux sample contains start and end times in
monotonic microseconds, then current, anonymous and file charges in
bytes. A thread samples about every 5 ms while the request runs. The
request peak uses both boundary readings and samples wholly within the
request. The pair peak uses the two request peaks, readings while the
second request waits, and the two response snapshots. Growth for the
pair is measured above the guard's initial total charge. Differences
between policies are paired by block. Samples may miss brief spikes.
The process-lifetime cgroup peak includes ingestion and cannot isolate
a single request.
