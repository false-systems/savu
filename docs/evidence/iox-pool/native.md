# IOx fork reproduction

InfluxDB at 185688a5a813016c0d26ec10abbad2ca770670ed pins its
[DataFusion fork](https://github.com/influxdata/arrow-datafusion/tree/e9e2e6d36bf63e39f746f82ee9b33c47feb65361)
at e9e2e6d36bf63e39f746f82ee9b33c47feb65361, DataFusion 52.5.0
and Arrow 57.3.1. Use a clean checkout and a separate build directory.
The host needs protoc and its standard include files. In the recorded
run protoc 33.5 lacked the include directory. We set PROTOC_INCLUDE
to the include directory of protoc-bin-vendored-linux-x86_64 3.3.0.
No source in the checkout changed.

```sh
set -eu
git clone https://github.com/influxdata/influxdb.git upstream
git -C upstream checkout --detach 185688a5a813016c0d26ec10abbad2ca770670ed
export CARGO_PROFILE_TEST_DEBUG=0 CARGO_PROFILE_DEV_DEBUG=0
export CARGO_INCREMENTAL=0 RUSTFLAGS='--cfg tokio_unstable'
cargo +1.98.1 test --manifest-path upstream/Cargo.toml -j 4 --locked \
  --target-dir "$PWD/target" -p iox_query --lib memory_pool::tests::
```

The [reservation control](reserve.csv) replays the 55.2.0 request size
on the fork's memory pool. It is independent of the SQL observations.
The fork SQL host embeds lines 118–247 of the upstream pool unmodified
and aliases the context Result type. The observer uses DataFusion 52's
pool trait. The matching Rust dependency artifacts are those built by
the command above. If the Tokio artifact hash differs in a fresh build,
select the runtime dependency with the rt-multi-thread feature in
target/debug/.fingerprint. The recorded [link command](fork.sh)
shows the original selection. Run in a scratch directory to keep the
archived calibration separate.

```sh
mkdir rerun
cp fork.rs fork.sh native_reservations.sh rerun/
(cd rerun && sh native_reservations.sh ../target ../upstream > reserve.csv)
(cd rerun && sh fork.sh ../target && ./fork > fork.csv)
python3 -B check.py rerun/fork.csv --fork
```

The first isolated run used the same fork host with the original three
serial cutoffs. The second used the [revised schedule](fork-plan.md).
Both calibrations run only the two solo queries. The [generator](native_host.py)
uses comparison.rs from generate.py and the downloaded InfluxDB checkout.

Both filtered [IOx unit tests](upstream-tests.log) passed with Cargo.
The UDF build script downloaded its pinned WebAssembly artifacts during
compilation. The standalone host used the DataFusion and Tokio libraries
from the same target directory. The regular Cargo command in README.md
covers the DataFusion 55 port only.
