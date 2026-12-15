# Collection interruption

The original runner exited with status 143 after saving services 1–51.
It announced service 52 (b320-SL-A-3-default-0) but produced no record
for it. Neither the worker nor systemd-run was still running. No exit
status, measurement or reason for termination is available for that
service. The prefix digest below covers the header and 51 saved records.

This is a deviation from the no-retry plan. Keep all completed records,
use a new process for service 52, and run the remaining cases once in
their frozen order. Use shorter invocations of the same experiment
runner functions. Check the original schedule, executable and saved
prefix before appending. Mark service 52 as a replacement. Also report
the primary comparison excluding the entire affected matched pair,
services 51 and 52. This note and the prefix digest precede continuation.
