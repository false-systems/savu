# Local Ahti with Savu

This experiment builds a real Ahti server from commit
`466d43e554fe025bc9008cddc428d3420beab291` in a temporary directory.
It adds Savu to the server's dependencies, wraps the existing jemalloc
allocator with Savu's counter, exposes the existing DataFusion pool to
the sampler, and counts active stream collections. No change is made to
the source checkout, query limits or admission logic by the build.
See the [local results](../../docs/ahti-local-result.md).

## Start a fresh instance

Use native x86-64 Linux, cgroup v2 with a user systemd manager, Python
3.11+, GNU tar, Git, the pinned Rust toolchain, a C/C++ toolchain and
Ahti's cached dependencies. The build is offline and checks that Savu
is the only added package. The paths below start at the Savu root.
Replace the sibling checkout path if necessary.

```sh
d=experiments/ahti-local
python3 -B "$d/build.py" ../ahti
python3 -B "$d/local.py" start
python3 -B "$d/local.py" seed
python3 -B "$d/local.py" status
python3 -B "$d/local.py" query
```

The service is a transient user unit named `savu-ahti-local.service`.
It binds only to 127.0.0.1. HTTP uses 18080, append gRPC uses 18051
and Flight SQL uses 18052. Check readiness at
[readyz](http://127.0.0.1:18080/readyz). The authenticated `query`
command returns the distinct record ID count. The launcher creates
private random credentials under `target/instance/ahti.toml`. Keep that
file private. The server sees a 1 GiB memory limit and zero swap.
Ahti allows four query slots and a shared 256 MiB pool with spill
disabled. The Tokio runtime uses four workers.

Stop with `python3 -B experiments/ahti-local/local.py stop`. Use
`start` again to reopen the same local store. Only seed an empty
store. The service is not enabled at boot. Its data and credentials
are in the ignored experiment target directory. Treat this as a
disposable fixture. Cleaning that directory would destroy the store.

## Run the workload

Run one driver at a time, with no external traffic. Each output
directory must be new. The first run adds 12,288 synthetic records.
The fixed-size run only reads. Each records three passes. Sampling
runs only while `target/instance/memory.enabled` exists. The driver
creates and removes the marker. In between, the service stays ready.

```sh
out=$(mktemp -d)
python3 -B "$d/run.py" run "$out/first"
python3 -B "$d/run.py" check "$out/first"
python3 -B "$d/run.py" fixed "$out/fixed"
python3 -B "$d/run.py" check "$out/fixed"
```

The trace contains timestamps, counts and bytes. The event file records
the binary hashes, row counts, request windows and cgroup event counters.
No tokens, record contents or SQL strings are written into the evidence.
The reported maxima for different fields can occur at different times.
Use `highest_current_sample` for one sequential reading of all fields.
The `unconfirmed` list names windows with no sample showing the intended
overlap. A completed request alone does not demonstrate overlap.

## Replay the observations offline

These commands read only the checked-in evidence. They require no
running server, Ahti checkout or credentials.

```sh
d=experiments/ahti-local
e=docs/evidence/ahti-local
sha256sum --check "$e/manifest.sha256"
python3 -B "$d/run.py" check "$e/first" | cmp - "$e/report.json"
python3 -B "$d/run.py" check "$e/fixed" | cmp - "$e/fixed.json"
python3 -B "$d/plot.py" "$e/fixed" | cmp - "$e/memory.svg"
```
