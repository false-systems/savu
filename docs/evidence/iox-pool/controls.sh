#!/bin/sh
set -eu
deps=$2/target/debug/deps
cat comparison.rs controls.rs > tests.rs
python3 -B - "$1" <<'PY'
# Check the upstream accounting assertions against DF 55.2.0, omitting
# the precise DF 52.5.0 error text and checking only its typed variant.
from pathlib import Path
import sys
src=(Path(sys.argv[1])/"core/iox_query/src/memory_pool.rs").read_text()
body=src[src.index("#[cfg(test)]\nmod tests {"):src.index("    #[test]\n    fn test_oom_tracking_memory_pool")]
body=body.replace("    use test_helpers::assert_error;","").replace("OomTrackingMemoryPool, ","")
body=body[:body.index("        assert_error!(")]+"        assert!(matches!(result,Err(DataFusionError::ResourcesExhausted(_))));\n"+body[body.index("        // Verify that the reserved memory for query 3"):]
with open("tests.rs","a") as out:
    out.write(body+"}\n")
PY
rustc +1.97.1 --edition 2024 --test -L dependency="$deps" --extern datafusion="$deps/libdatafusion-84fd9f6195f23dc2.rlib" --extern tokio="$deps/libtokio-78b7a052d887a21d.rlib" -Cstrip=symbols -o controls tests.rs
./controls --test-threads=1 --nocapture
