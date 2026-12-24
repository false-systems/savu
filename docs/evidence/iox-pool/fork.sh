#!/bin/sh
set -eu
d=$1/debug/deps
set -- "$d"/libdatafusion-*.rlib "$d"/libtokio-96a5b6537f551389.rlib
test "$#" = 2
rustc +1.98.1 --edition 2024 --cfg tokio_unstable -L dependency="$d" --extern datafusion="$1" --extern tokio="$2" -Cstrip=symbols -o fork fork.rs
./fork calibrate > calibration.csv
cat calibration.csv
